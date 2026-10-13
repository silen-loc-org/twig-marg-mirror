use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempProject(PathBuf);

struct McpSession {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<std::process::ChildStdout>,
    stderr: Option<ChildStderr>,
}

impl TempProject {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("margaret-mcp-test-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).expect("temporary project directory should be created");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn write_source(&self, contents: &str) {
        let source_path = self.path().join("src/lib.rs");
        fs::create_dir_all(source_path.parent().expect("source path has parent"))
            .expect("source directory should be created");
        fs::write(source_path, contents).expect("Rust fixture should be written");
    }

    fn write_file(&self, relative_path: &str, contents: &str) {
        let path = self.path().join(relative_path);
        fs::create_dir_all(path.parent().expect("fixture path has parent"))
            .expect("fixture directory should be created");
        fs::write(path, contents).expect("fixture file should be written");
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl McpSession {
    fn start(project: &TempProject) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_marg"))
            .arg("mcp")
            .current_dir(project.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env_remove("RUSTFLAGS")
            .env_remove("RUSTDOCFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .spawn()
            .expect("MCP server should start");
        let stdin = child.stdin.take().expect("MCP server should have stdin");
        let stdout = BufReader::new(child.stdout.take().expect("MCP server should have stdout"));
        let stderr = child.stderr.take();
        let mut session = Self {
            child,
            stdin: Some(stdin),
            stdout,
            stderr,
        };

        session.send(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"marg-test","version":"0.1.0"}}}"#,
        );
        session.response(1);
        session.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        session
    }

    fn audit(&mut self, id: u64) -> serde_json::Value {
        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": { "name": "audit_project", "arguments": {} }
        });
        self.send(&request.to_string());
        self.response(id)
            .pointer("/result/structuredContent")
            .cloned()
            .expect("audit call should return structured content")
    }

    fn finish(&mut self) {
        drop(self.stdin.take());
        let mut trailing_output = String::new();
        self.stdout
            .read_to_string(&mut trailing_output)
            .expect("MCP server stdout should close cleanly");
        let status = self.child.wait().expect("MCP server should exit");
        let mut stderr = String::new();
        if let Some(mut stream) = self.stderr.take() {
            stream
                .read_to_string(&mut stderr)
                .expect("MCP server stderr should be readable");
        }
        assert!(status.success(), "MCP server failed: {stderr}");
    }

    fn send(&mut self, request: &str) {
        send_request(
            self.stdin.as_mut().expect("MCP session should be open"),
            request,
        );
    }

    fn response(&mut self, id: u64) -> serde_json::Value {
        let mut line = String::new();
        loop {
            line.clear();
            let bytes = self
                .stdout
                .read_line(&mut line)
                .expect("MCP response should be readable");
            assert_ne!(bytes, 0, "MCP server closed before response {id}");
            let response: serde_json::Value =
                serde_json::from_str(&line).expect("stdout must contain only JSON-RPC frames");
            if response.get("id") == Some(&serde_json::json!(id)) {
                return response;
            }
        }
    }
}

impl Drop for McpSession {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[test]
fn mcp_stdio_advertises_and_calls_the_audit_tool() {
    let project = TempProject::new();
    project.write_source("fn simple() {}\n");
    let responses = run_mcp(&project, true);

    let tools = responses
        .iter()
        .find(|response| response.get("id") == Some(&serde_json::json!(2)))
        .and_then(|response| response.pointer("/result/tools"))
        .and_then(serde_json::Value::as_array)
        .expect("tools/list response should contain tools");
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "audit_project");

    let result = result_for_call(&responses, 3);
    assert_eq!(result["status"], "clear");
    assert_eq!(result["verification_complete"], true);
    assert_eq!(result["complexity"]["total"], 1);
    assert_eq!(result["functions"][0]["name"], "simple");
    assert!(result["summary"]
        .as_str()
        .unwrap()
        .contains("Margaret audit completed."));

    let report_path = project.path().join(result["report_path"].as_str().unwrap());
    let report = fs::read_to_string(report_path).expect("Markdown report should be written");
    assert!(report.contains("`simple` | 1"));
    assert!(result["report_markdown"]
        .as_str()
        .unwrap()
        .contains("Function complexity ranking"));
}

#[test]
fn mcp_audit_reruns_and_replaces_the_dated_report() {
    let project = TempProject::new();
    project.write_source("fn simple() {}\n");
    let mut session = McpSession::start(&project);

    let first = session.audit(2);
    assert_eq!(first["complexity"]["total"], 1);
    let report_path = first["report_path"].as_str().unwrap().to_owned();

    project.write_source("fn changed() { if true {} if false {} }\n");
    let second = session.audit(3);
    assert_eq!(second["complexity"]["total"], 3);
    assert_eq!(second["functions"][0]["name"], "changed");
    assert_eq!(second["report_path"], report_path);
    session.finish();

    let report = fs::read_to_string(project.path().join(report_path))
        .expect("latest dated report should be readable");
    assert!(report.contains("`changed` | 3"));
    assert!(!report.contains("`simple` | 1"));
}

#[test]
fn mcp_marks_all_rust_allow_and_expect_attributes_as_blockers() {
    let project = TempProject::new();
    project.write_source(
        r##"#![allow(clippy::all)]
#[expect(dead_code)]
fn expected() {}
#[cfg_attr(test, allow(warnings))]
fn conditional() {}
// #[allow(unused)]
const TEXT: &str = "#[allow(unused)]";
"##,
    );

    let result = result_for_call(&run_mcp(&project, false), 3);

    assert_eq!(result["status"], "blocked");
    assert_eq!(result["verification_complete"], true);
    let suppressions = result["blocking_suppressions"].as_array().unwrap();
    assert_eq!(suppressions.len(), 3);
    assert_eq!(suppressions[0]["mechanism"], "rust_allow_attribute");
    assert_eq!(suppressions[0]["lint_names"][0], "clippy::all");
    assert_eq!(suppressions[1]["mechanism"], "rust_expect_attribute");
    assert_eq!(suppressions[2]["lint_names"][0], "warnings");
    assert!(!result["report_markdown"]
        .as_str()
        .unwrap()
        .contains("No supported lint-suppression mechanisms found"));
}

#[test]
fn mcp_blocks_cargo_lint_levels_and_compiler_flags() {
    let project = TempProject::new();
    project.write_source("fn example() {}\n");
    project.write_file(
        "Cargo.toml",
        r#"[package]
name = "fixture"
version = "0.1.0"
edition = "2021"

[lints.clippy]
all = "allow"
"#,
    );
    project.write_file(
        ".cargo/config.toml",
        r#"[build]
rustflags = ["-A", "warnings", "--cap-lints=allow"]

[target.'cfg(unix)']
rustflags = ["--allow=dead_code"]
"#,
    );

    let result = result_for_call(&run_mcp(&project, false), 3);

    assert_eq!(result["status"], "blocked");
    let suppressions = result["blocking_suppressions"].as_array().unwrap();
    assert_eq!(suppressions.len(), 4);
    assert!(suppressions
        .iter()
        .any(|finding| finding["mechanism"] == "cargo_lint_level"));
    assert_eq!(
        suppressions
            .iter()
            .filter(|finding| finding["mechanism"] == "rust_compiler_flag")
            .count(),
        3
    );
}

#[test]
fn mcp_treats_malformed_config_as_incomplete_and_visible_rustflags_as_blocking() {
    let project = TempProject::new();
    project.write_source("fn example() {}\n");
    project.write_file("Cargo.toml", "[lints.clippy\nall = \"allow\"\n");

    let incomplete = result_for_call(&run_mcp(&project, false), 3);
    assert_eq!(incomplete["status"], "incomplete");
    assert_eq!(incomplete["verification_complete"], false);
    assert_eq!(incomplete["scan_warnings"][0]["path"], "Cargo.toml");
    assert_eq!(
        incomplete["blocking_suppressions"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    project.write_file("Cargo.toml", "[package]\nname = \"fixture\"\n");
    project.write_file(".cargo/config.toml", "include = [\"extra-lints.toml\"]\n");
    let included = result_for_call(&run_mcp(&project, false), 3);
    assert_eq!(included["status"], "incomplete");
    assert_eq!(included["verification_complete"], false);
    assert!(included["scan_warnings"][0]["message"]
        .as_str()
        .unwrap()
        .contains("included Cargo"));

    project.write_file(".cargo/config.toml", "");
    let blocked = result_for_call(
        &run_mcp_with_rustflags(&project, false, Some("-A warnings")),
        3,
    );
    assert_eq!(blocked["status"], "blocked");
    assert_eq!(blocked["verification_complete"], true);
    assert_eq!(
        blocked["blocking_suppressions"][0]["mechanism"],
        "rust_compiler_flag"
    );
    assert_eq!(
        blocked["blocking_suppressions"][0]["path"],
        "<environment:RUSTFLAGS>"
    );

    let encoded = result_for_call(
        &run_mcp_with_encoded_rustflags(&project, false, Some("--cap-lints\u{1f}allow")),
        3,
    );
    assert_eq!(encoded["status"], "blocked");
    assert_eq!(
        encoded["blocking_suppressions"][0]["path"],
        "<environment:CARGO_ENCODED_RUSTFLAGS>"
    );
}

#[test]
fn mcp_treats_unreadable_sources_as_incomplete_even_with_blockers() {
    let project = TempProject::new();
    project.write_source("#[allow(warnings)]\nfn blocked() {}\n");
    project.write_file("src/unreadable.rs", "");
    fs::write(project.path().join("src/unreadable.rs"), [0xff, 0xfe])
        .expect("invalid UTF-8 fixture should be written");

    let result = result_for_call(&run_mcp(&project, false), 3);

    assert_eq!(result["status"], "blocked");
    assert_eq!(result["verification_complete"], false);
    assert_eq!(result["blocking_suppressions"].as_array().unwrap().len(), 1);
    assert_eq!(result["scan_warnings"].as_array().unwrap().len(), 1);
}

fn run_mcp(project: &TempProject, list_tools: bool) -> Vec<serde_json::Value> {
    run_mcp_with_rustflags(project, list_tools, None)
}

fn run_mcp_with_rustflags(
    project: &TempProject,
    list_tools: bool,
    rustflags: Option<&str>,
) -> Vec<serde_json::Value> {
    run_mcp_with_environment(project, list_tools, rustflags, None)
}

fn run_mcp_with_encoded_rustflags(
    project: &TempProject,
    list_tools: bool,
    encoded_rustflags: Option<&str>,
) -> Vec<serde_json::Value> {
    run_mcp_with_environment(project, list_tools, None, encoded_rustflags)
}

fn run_mcp_with_environment(
    project: &TempProject,
    list_tools: bool,
    rustflags: Option<&str>,
    encoded_rustflags: Option<&str>,
) -> Vec<serde_json::Value> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_marg"));
    command
        .arg("mcp")
        .current_dir(project.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("RUSTFLAGS")
        .env_remove("RUSTDOCFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS");
    if let Some(rustflags) = rustflags {
        command.env("RUSTFLAGS", rustflags);
    }
    if let Some(encoded_rustflags) = encoded_rustflags {
        command.env("CARGO_ENCODED_RUSTFLAGS", encoded_rustflags);
    }
    let mut child = command.spawn().expect("MCP server should start");

    let mut stdin = child.stdin.take().expect("MCP server should have stdin");
    send_request(
        &mut stdin,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"marg-test","version":"0.1.0"}}}"#,
    );
    send_request(
        &mut stdin,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    );
    if list_tools {
        send_request(
            &mut stdin,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        );
    }
    send_request(
        &mut stdin,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"audit_project","arguments":{}}}"#,
    );
    drop(stdin);

    let output = child
        .wait_with_output()
        .expect("MCP server should finish after stdin closes");
    assert!(
        output.status.success(),
        "MCP server failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("MCP output should be UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("stdout must contain only JSON-RPC frames"))
        .collect()
}

fn result_for_call(responses: &[serde_json::Value], id: u64) -> serde_json::Value {
    responses
        .iter()
        .find(|response| response.get("id") == Some(&serde_json::json!(id)))
        .and_then(|response| response.pointer("/result/structuredContent"))
        .cloned()
        .expect("tools/call response should contain a structured audit result")
}

fn send_request(stdin: &mut impl Write, request: &str) {
    writeln!(stdin, "{request}").expect("MCP request should be written");
}
