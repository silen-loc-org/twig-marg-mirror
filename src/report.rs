use std::fs;
use std::path::{Path, PathBuf};

use crate::{AuditError, AuditReport, FileMetric};

pub fn render_markdown(report: &AuditReport) -> String {
    let total_bytes: u64 = report.files.iter().map(|file| file.bytes).sum();
    let total_lines: usize = report.files.iter().map(|file| file.physical_lines).sum();
    let mut markdown = format!(
        "## File size summary\n\n\
         - Rust source files discovered: {}\n\
         - Files measured: {}\n\
         - Files skipped with read warnings: {}\n\
         - Total source size: {total_bytes} bytes\n\
         - Total physical lines: {total_lines}\n\n\
         ## Rust source file sizes\n\n\
         | File | Bytes | Physical lines |\n\
         | --- | ---: | ---: |\n",
        report.discovered_source_count,
        report.files.len(),
        report.warnings.len(),
    );

    let mut files: Vec<&FileMetric> = report.files.iter().collect();
    files.sort_by(|left, right| {
        right
            .bytes
            .cmp(&left.bytes)
            .then_with(|| right.physical_lines.cmp(&left.physical_lines))
            .then_with(|| left.path.cmp(&right.path))
    });
    if files.is_empty() {
        markdown.push_str("| _No readable Rust source files found_ | 0 | 0 |\n");
    } else {
        for file in files {
            markdown.push_str(&format!(
                "| `{}` | {} | {} |\n",
                markdown_path(&file.path),
                file.bytes,
                file.physical_lines,
            ));
        }
    }

    if !report.warnings.is_empty() {
        markdown.push_str("\n## Scan warnings\n\n");
        for warning in &report.warnings {
            markdown.push_str(&format!(
                "- `{}`: {}\n",
                markdown_path(&warning.path),
                warning.message
            ));
        }
    }

    markdown
}

pub fn render_summary(report: &AuditReport, report_path: &Path) -> String {
    let total_bytes: u64 = report.files.iter().map(|file| file.bytes).sum();
    let total_lines: usize = report.files.iter().map(|file| file.physical_lines).sum();
    format!(
        "Margaret file size report completed.\n\
         Rust source files discovered: {} ({} measured, {} skipped)\n\
         Source size: {total_bytes} bytes across {total_lines} physical lines\n\
         Detailed report: {}",
        report.discovered_source_count,
        report.files.len(),
        report.warnings.len(),
        markdown_path(report_path)
    )
}

pub fn write_report(
    root: &Path,
    utc_date: &str,
    report: &AuditReport,
) -> Result<PathBuf, AuditError> {
    let relative_path = PathBuf::from("docs")
        .join("reports")
        .join(format!("report-marge-{utc_date}.md"));
    let absolute_path = root.join(&relative_path);
    let report_directory = absolute_path.parent().unwrap_or(root);

    fs::create_dir_all(report_directory).map_err(|source| AuditError::ReportWrite {
        path: report_directory.to_path_buf(),
        source,
    })?;

    let contents = format!(
        "# Margaret File Size Report\n\nAudit date (UTC): {utc_date}\n\n{}",
        render_markdown(report)
    );
    fs::write(&absolute_path, contents).map_err(|source| AuditError::ReportWrite {
        path: absolute_path,
        source,
    })?;

    Ok(relative_path)
}

fn markdown_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace('|', "\\|")
}
