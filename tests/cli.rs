use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

use margaret::{audit_project, AuditError};

struct TempProject(PathBuf);

impl TempProject {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("margaret-cli-test-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).expect("temporary project directory should be created");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_marg"))
            .args(args)
            .current_dir(self.path())
            .output()
            .expect("marg should start")
    }

    fn write_source(&self, relative_path: &str, contents: &str) {
        let path = self.path().join(relative_path);
        fs::create_dir_all(
            path.parent()
                .expect("source should have a parent directory"),
        )
        .expect("source parent should be created");
        fs::write(path, contents).expect("fixture source should be written");
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cli_writes_a_dated_report_and_prints_project_totals() {
    let project = TempProject::new();
    project.write_source("src/lib.rs", "fn alpha() {}\n");
    project.write_source("nested/beta.rs", "pub fn beta() {}\n");
    project.write_source("target/ignored.rs", "fn ignored_target() {}\n");
    project.write_source(".git/ignored.rs", "fn ignored_git() {}\n");

    let output = project.run(&[]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert!(stdout.contains("Margaret audit completed."));
    assert!(stdout.contains("Rust source files discovered: 2 (2 measured, 0 skipped)"));
    assert!(stdout.contains("Source size: 31 bytes across 2 physical lines"));

    let report_dir = project.path().join("docs").join("reports");
    let reports = fs::read_dir(&report_dir)
        .expect("report directory should be created")
        .collect::<Result<Vec<_>, _>>()
        .expect("report directory should be readable");
    assert_eq!(reports.len(), 1);

    let report_path = reports[0].path();
    let filename = reports[0].file_name().to_string_lossy().into_owned();
    assert!(filename.starts_with("report-marge-"));
    assert!(filename.ends_with(".md"));
    assert!(stdout.contains(&format!("docs/reports/{filename}")));

    let report = fs::read_to_string(report_path).expect("report should be readable");
    assert!(report.contains("Audit date (UTC): "));
    assert!(report.contains("Rust source files discovered: 2"));
    assert!(report.contains("Total source size: 31 bytes"));
    assert!(report.contains("Total physical lines: 2"));
    assert!(report.contains("`src/lib.rs`"));
    assert!(report.contains("`nested/beta.rs`"));
    assert!(!report.contains("ignored_target"));
    assert!(!report.contains("ignored_git"));

    project.write_source("fresh.rs", "fn fresh() {}\n");
    let rerun = project.run(&[]);
    assert!(rerun.status.success());
    let reports = fs::read_dir(&report_dir)
        .expect("report directory should remain readable")
        .collect::<Result<Vec<_>, _>>()
        .expect("report directory entries should be readable");
    assert_eq!(reports.len(), 1, "same-day runs should replace the report");
    let rewritten =
        fs::read_to_string(reports[0].path()).expect("rewritten report should be readable");
    assert!(rewritten.contains("Rust source files discovered: 3"));
}

#[test]
fn cli_reports_lint_suppressions_and_underscore_binding_candidates() {
    let project = TempProject::new();
    project.write_source(
        "src/lib.rs",
        r##"#[allow(clippy::unwrap_used, unused_variables)]
fn demo(_quiet: usize, _used: usize) {
    let _hidden = 1;
    consume(_used);
    let fake = r#"#[allow(clippy::all)] let _ghost = 0;"#;
}

#[expect(dead_code)]
fn expected() {}

#[cfg_attr(test, allow(clippy::pedantic, clippy::all))]
fn conditional() {}

// #[allow(clippy::panic)] let _commented = 1;
"##,
    );

    let output = project.run(&[]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert!(stdout.contains("Audit status: BLOCKED"));
    assert!(stdout.contains("Hard-blocking lint suppressions: 3"));
    assert!(
        stdout.contains("Likely unused underscore-prefixed bindings: 2"),
        "unexpected CLI summary: {stdout}"
    );

    let reports = fs::read_dir(project.path().join("docs/reports"))
        .expect("report directory should exist")
        .collect::<Result<Vec<_>, _>>()
        .expect("report directory should be readable");
    let report = fs::read_to_string(reports[0].path()).expect("report should be readable");

    assert!(report.contains("`clippy::unwrap_used`"));
    assert!(report.contains("`unused_variables`"));
    assert!(report.contains("`dead_code`"));
    assert!(report.contains("`clippy::pedantic`"));
    assert!(report.contains("`_quiet`"));
    assert!(report.contains("`_used`"));
    assert!(report.contains("`_hidden`"));
    assert!(report.contains("Likely unused"));
    assert!(report.contains("Referenced or ambiguous"));
    assert!(!report.contains("clippy::panic"));
    assert!(!report.contains("_commented"));
    assert!(!report.contains("_ghost"));
}

#[test]
fn audit_measures_utf8_bytes_and_physical_lines() {
    let project = TempProject::new();
    let source = "fn café() {}\nfn final_line() {}";
    project.write_source("src/lib.rs", source);

    let report = audit_project(project.path()).expect("project should be auditable");

    assert_eq!(report.discovered_source_count, 1);
    assert_eq!(report.files.len(), 1);
    assert_eq!(report.files[0].bytes, source.len() as u64);
    assert_eq!(report.files[0].physical_lines, 2);
}

#[test]
fn cli_ranks_function_complexity_and_flags_threshold_boundaries() {
    let project = TempProject::new();
    project.write_source(
        "src/complex.rs",
        "fn complex(value: Option<bool>, left: bool, right: bool) -> Option<()> {\n\
             if left && right || value.is_some() {}\n\
             for _item in 0..1 { while false {} }\n\
             loop { break; }\n\
             let _result = value?;\n\
             match value {\n\
                 Some(true) => {},\n\
                 Some(false) => {},\n\
                 None => {},\n\
             }\n\
             Some(())\n\
         }\n",
    );
    project.write_source("src/simple.rs", "fn simple() {}\n");
    project.write_source("src/boundary.rs", &"\n".repeat(500));
    project.write_source("src/large.rs", &"\n".repeat(501));

    let output = project.run(&[]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert!(stdout.contains("Functions analyzed: 2 (1 complexity hotspots)"));
    assert!(stdout.contains("Large-file review hotspots: 1"));

    let reports = fs::read_dir(project.path().join("docs/reports"))
        .expect("report directory should exist")
        .collect::<Result<Vec<_>, _>>()
        .expect("report directory should be readable");
    let report = fs::read_to_string(reports[0].path()).expect("report should be readable");

    assert!(report.contains("Average estimated function complexity: 5.5"));
    assert!(report.contains("Maximum estimated function complexity: 10"));
    assert!(report.contains("Function hotspot: estimated complexity of 10 or higher"));
    assert!(report.contains("Large file: more than 500 physical lines"));
    assert!(report.contains("`src/complex.rs` | 1 | `complex` | 10 | Review hotspot"));
    assert!(report.contains("`src/simple.rs` | 1 | `simple` | 1 | —"));
    assert!(
        report.contains("`src/boundary.rs` | 500 | 500 | —"),
        "missing 500-line boundary row:\n{report}"
    );
    assert!(report.contains("`src/large.rs`"));
    assert!(report.contains("501 | Large file"));
}

#[test]
fn audit_discovers_sorted_rust_files_and_skips_build_and_git_directories() {
    let project = TempProject::new();
    project.write_source("z.rs", "");
    project.write_source("a.rs", "");
    project.write_source("nested/mod.rs", "");
    project.write_source("target/ignored.rs", "");
    project.write_source(".git/ignored.rs", "");

    let report = audit_project(project.path()).expect("project should be auditable");
    let paths: Vec<_> = report
        .files
        .iter()
        .map(|file| file.path.to_string_lossy().replace('\\', "/"))
        .collect();

    assert_eq!(paths, ["a.rs", "nested/mod.rs", "z.rs"]);
}

#[test]
fn cli_continues_after_an_invalid_utf8_source_file() {
    let project = TempProject::new();
    project.write_source("src/good.rs", "fn good() {}\n");
    let invalid_source = project.path().join("src/invalid.rs");
    fs::write(&invalid_source, [0xff, 0xfe]).expect("invalid UTF-8 fixture should be written");

    let output = project.run(&[]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert!(stdout.contains("Rust source files discovered: 2 (1 measured, 1 skipped)"));
    let reports = fs::read_dir(project.path().join("docs/reports"))
        .expect("report directory should exist")
        .collect::<Result<Vec<_>, _>>()
        .expect("report directory should be readable");
    let report = fs::read_to_string(reports[0].path()).expect("report should be readable");
    assert!(report.contains("## Scan warnings"));
    assert!(report.contains("`src/invalid.rs`"));
    assert!(report.contains("`src/good.rs`"));
}

#[test]
fn cli_returns_an_error_when_the_report_directory_cannot_be_created() {
    let project = TempProject::new();
    project.write_source("src/good.rs", "fn good() {}\n");
    project.write_source("docs/reports", "this path is a file, not a directory");

    let output = project.run(&[]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(stderr.contains("could not write report"));
    assert!(output.stdout.is_empty());
}

#[test]
fn audit_returns_a_discovery_error_for_a_missing_root() {
    let project = TempProject::new();
    let missing_root = project.path().join("does-not-exist");

    let error = audit_project(&missing_root).expect_err("missing root should fail discovery");

    assert!(matches!(error, AuditError::Discovery { .. }));
}

#[cfg(unix)]
#[test]
fn audit_does_not_follow_symlinked_files_or_directories() {
    use std::os::unix::fs::symlink;

    let project = TempProject::new();
    let external = TempProject::new();
    external.write_source("outside.rs", "fn outside() {}\n");
    symlink(external.path(), project.path().join("linked-dir"))
        .expect("directory symlink should be created");
    symlink(
        external.path().join("outside.rs"),
        project.path().join("linked.rs"),
    )
    .expect("file symlink should be created");

    let report = audit_project(project.path()).expect("project should be auditable");

    assert!(report.files.is_empty());
    assert_eq!(report.discovered_source_count, 0);
}

#[test]
fn cli_rejects_unexpected_arguments() {
    let project = TempProject::new();
    let output = project.run(&["--help"]);

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(stderr.starts_with("marg: "));
    assert!(stderr.contains("this command takes no arguments"));
    assert!(!project.path().join("docs/reports").exists());
}

#[test]
fn workspace_contains_no_lint_suppression_attributes_or_levels() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"));

    let report = audit_project(workspace).expect("Margaret workspace should be auditable");

    assert!(
        report.lint_suppressions.is_empty(),
        "Margaret must not silence lints: {:#?}",
        report.lint_suppressions
    );
}
