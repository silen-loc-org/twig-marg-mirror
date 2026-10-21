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

    fn write_source(&self, relative_path: &str, contents: &[u8]) {
        let path = self.path().join(relative_path);
        fs::create_dir_all(path.parent().expect("source path has parent"))
            .expect("source directory should be created");
        fs::write(path, contents).expect("Rust fixture should be written");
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
        writeln!(
            self.stdin.as_mut().expect("MCP session should be open"),
            "{request}"
        )
        .expect("MCP request should be written");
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
fn mcp_exposes_only_file_size_and_length_metrics() {
    let project = TempProject::new();
    project.write_source("src/lib.rs", b"fn alpha() {}\n");
    project.write_source("nested/beta.rs", b"beta\nlast");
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
    assert_eq!(result["discovered_source_count"], 2);
    assert_eq!(result["verification_complete"], true);
    assert_eq!(result["total_bytes"], 23);
    assert_eq!(result["total_physical_lines"], 3);
    let files = result["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(
        files[0],
        serde_json::json!({
            "path": "nested/beta.rs", "bytes": 9, "physical_lines": 2
        })
    );
    assert_eq!(
        files[1],
        serde_json::json!({
        "path": "src/lib.rs", "bytes": 14, "physical_lines": 1
        })
    );
    assert!(result.get("functions").is_none());
    assert!(result.get("blocking_suppressions").is_none());
    assert!(result.get("complexity").is_none());
    assert!(result.get("underscore_bindings").is_none());

    let report_path = project.path().join(result["report_path"].as_str().unwrap());
    let report = fs::read_to_string(report_path).expect("Markdown report should be written");
    assert!(report.contains("`nested/beta.rs` | 9 | 2"));
    assert!(report.contains("`src/lib.rs` | 14 | 1"));
    assert!(!report.contains("complexity"));
    assert!(result["report_markdown"]
        .as_str()
        .unwrap()
        .contains("File size summary"));
}

#[test]
fn mcp_reruns_measurements_and_replaces_the_dated_report() {
    let project = TempProject::new();
    project.write_source("src/lib.rs", b"a\n");
    let mut session = McpSession::start(&project);

    let first = session.audit(2);
    assert_eq!(first["total_bytes"], 2);
    let report_path = first["report_path"].as_str().unwrap().to_owned();

    project.write_source("src/lib.rs", b"changed\nagain\n");
    let second = session.audit(3);
    assert_eq!(second["total_bytes"], 14);
    assert_eq!(second["files"][0]["physical_lines"], 2);
    assert_eq!(second["report_path"], report_path);
    session.finish();

    let report = fs::read_to_string(project.path().join(report_path))
        .expect("latest dated report should be readable");
    assert!(report.contains("`src/lib.rs` | 14 | 2"));
}

#[test]
fn mcp_measures_non_utf8_source_bytes_without_analysis() {
    let project = TempProject::new();
    project.write_source("src/bytes.rs", &[0xff, b'\n', 0xfe]);

    let result = result_for_call(&run_mcp(&project, false), 3);

    assert_eq!(result["verification_complete"], true);
    assert_eq!(result["files"][0]["bytes"], 3);
    assert_eq!(result["files"][0]["physical_lines"], 2);
    assert!(result["scan_warnings"].as_array().unwrap().is_empty());
}

fn run_mcp(project: &TempProject, list_tools: bool) -> Vec<serde_json::Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_marg"))
        .arg("mcp")
        .current_dir(project.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("MCP server should start");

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
        .expect("tools/call response should contain structured file metrics")
}

fn send_request(stdin: &mut impl Write, request: &str) {
    writeln!(stdin, "{request}").expect("MCP request should be written");
}
