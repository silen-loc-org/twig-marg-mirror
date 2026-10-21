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

    fn write_source(&self, relative_path: &str, contents: &[u8]) {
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
fn cli_writes_a_dated_report_with_only_file_size_metrics() {
    let project = TempProject::new();
    project.write_source("src/lib.rs", "fn alpha() {}\n".as_bytes());
    project.write_source("nested/beta.rs", "pub fn beta() {}\n".as_bytes());
    project.write_source("target/ignored.rs", b"ignored");
    project.write_source(".git/ignored.rs", b"ignored");

    let output = project.run(&[]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert!(stdout.contains("Margaret file size report completed."));
    assert!(stdout.contains("Rust source files discovered: 2 (2 measured, 0 skipped)"));
    assert!(stdout.contains("Source size: 31 bytes across 2 physical lines"));

    let report_dir = project.path().join("docs/reports");
    let reports = fs::read_dir(&report_dir)
        .expect("report directory should be created")
        .collect::<Result<Vec<_>, _>>()
        .expect("report directory should be readable");
    assert_eq!(reports.len(), 1);
    let filename = reports[0].file_name().to_string_lossy().into_owned();
    assert!(filename.starts_with("report-marge-"));
    assert!(filename.ends_with(".md"));
    assert!(stdout.contains(&format!("docs/reports/{filename}")));

    let report = fs::read_to_string(reports[0].path()).expect("report should be readable");
    assert!(report.contains("# Margaret File Size Report"));
    assert!(report.contains("Total source size: 31 bytes"));
    assert!(report.contains("Total physical lines: 2"));
    assert!(report.contains("`src/lib.rs`"));
    assert!(report.contains("`nested/beta.rs`"));
    assert!(!report.contains("complexity"));
    assert!(!report.contains("suppression"));
    assert!(!report.contains("underscore"));
    assert!(!report.contains("ignored"));
}

#[test]
fn audit_measures_raw_bytes_and_physical_lines_for_invalid_utf8() {
    let project = TempProject::new();
    let source = [0xff, b'\n', 0xfe];
    project.write_source("src/lib.rs", &source);

    let report = audit_project(project.path()).expect("project should be measurable");

    assert_eq!(report.discovered_source_count, 1);
    assert_eq!(report.files.len(), 1);
    assert_eq!(report.files[0].bytes, source.len() as u64);
    assert_eq!(report.files[0].physical_lines, 2);
    assert!(report.warnings.is_empty());
}

#[test]
fn audit_discovers_sorted_rust_files_and_skips_build_and_git_directories() {
    let project = TempProject::new();
    project.write_source("z.rs", b"");
    project.write_source("a.rs", b"");
    project.write_source("nested/mod.rs", b"");
    project.write_source("target/ignored.rs", b"");
    project.write_source(".git/ignored.rs", b"");

    let report = audit_project(project.path()).expect("project should be measurable");
    let paths: Vec<_> = report
        .files
        .iter()
        .map(|file| file.path.to_string_lossy().replace('\\', "/"))
        .collect();

    assert_eq!(paths, ["a.rs", "nested/mod.rs", "z.rs"]);
}

#[test]
fn cli_returns_an_error_when_the_report_directory_cannot_be_created() {
    let project = TempProject::new();
    project.write_source("src/good.rs", b"fn good() {}\n");
    project.write_source("docs/reports", b"this path is a file, not a directory");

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
    external.write_source("outside.rs", b"outside\n");
    symlink(external.path(), project.path().join("linked-dir"))
        .expect("directory symlink should be created");
    symlink(
        external.path().join("outside.rs"),
        project.path().join("linked.rs"),
    )
    .expect("file symlink should be created");

    let report = audit_project(project.path()).expect("project should be measurable");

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
