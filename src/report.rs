use std::fs;
use std::path::{Path, PathBuf};

use crate::{
    AuditError, AuditReport, FileMetric, FunctionMetric, SuppressionMechanism,
    COMPLEXITY_THRESHOLD, LARGE_FILE_LINE_THRESHOLD,
};

pub fn render_markdown(report: &AuditReport) -> String {
    let mut markdown = render_project_summary(report);
    append_file_inventory(report, &mut markdown);
    append_function_ranking(report, &mut markdown);
    append_suppression_findings(report, &mut markdown);
    append_underscore_bindings(report, &mut markdown);
    append_scan_warnings(report, &mut markdown);
    markdown
}

fn render_project_summary(report: &AuditReport) -> String {
    let total_bytes: u64 = report.files.iter().map(|file| file.bytes).sum();
    let total_lines: usize = report.files.iter().map(|file| file.physical_lines).sum();
    let complexity_total: usize = report
        .functions
        .iter()
        .map(|function| function.estimated_complexity)
        .sum();
    let average_complexity = if report.functions.is_empty() {
        "n/a".to_owned()
    } else {
        format!(
            "{:.1}",
            complexity_total as f64 / report.functions.len() as f64
        )
    };
    let maximum_complexity = report
        .functions
        .iter()
        .map(|function| function.estimated_complexity)
        .max();
    let complexity_hotspots = report
        .functions
        .iter()
        .filter(|function| function.estimated_complexity >= COMPLEXITY_THRESHOLD)
        .count();
    let large_files = report
        .files
        .iter()
        .filter(|file| file.physical_lines > LARGE_FILE_LINE_THRESHOLD)
        .count();
    let audit_status = audit_status(report);

    format!(
        "## Project summary\n\n\
         - Audit status: **{audit_status}**\n\
         - Rust source files discovered: {}\n\
         - Files measured: {}\n\
         - Files skipped with read warnings: {}\n\
         - Total source size: {total_bytes} bytes\n\
         - Total physical lines: {total_lines}\n\
         - Functions analyzed: {}\n\
         - Average estimated function complexity: {average_complexity}\n\
         - Maximum estimated function complexity: {}\n\
         - Complexity review hotspots (>= {COMPLEXITY_THRESHOLD}): {complexity_hotspots}\n\
         - Large-file review hotspots (> {LARGE_FILE_LINE_THRESHOLD} physical lines): {large_files}\n\
         - Hard-blocking lint suppressions: {}\n\
         - Likely unused underscore-prefixed bindings: {}\n\n\
         ## Review thresholds\n\n\
         - Function hotspot: estimated complexity of {COMPLEXITY_THRESHOLD} or higher.\n\
         - Large file: more than {LARGE_FILE_LINE_THRESHOLD} physical lines.\n\n",
        report.discovered_source_count,
        report.files.len(),
        report.warnings.len(),
        report.functions.len(),
        maximum_complexity.map_or_else(|| "n/a".to_owned(), |value| value.to_string()),
        report.lint_suppressions.len(),
        likely_unused_binding_count(report)
    )
}

fn append_file_inventory(report: &AuditReport, markdown: &mut String) {
    markdown.push_str(
        "## Rust source file inventory\n\n\
         | File | Bytes | Physical lines | Review status |\n\
         | --- | ---: | ---: | --- |\n",
    );
    let mut files: Vec<&FileMetric> = report.files.iter().collect();
    files.sort_by(|left, right| {
        right
            .physical_lines
            .cmp(&left.physical_lines)
            .then_with(|| right.bytes.cmp(&left.bytes))
            .then_with(|| left.path.cmp(&right.path))
    });
    if files.is_empty() {
        markdown.push_str("| _No readable Rust source files found_ | 0 | 0 | — |\n");
        return;
    }

    for file in files {
        let status = if file.physical_lines > LARGE_FILE_LINE_THRESHOLD {
            "Large file"
        } else {
            "—"
        };
        markdown.push_str(&format!(
            "| `{}` | {} | {} | {} |\n",
            markdown_path(&file.path),
            file.bytes,
            file.physical_lines,
            status
        ));
    }
}

fn append_function_ranking(report: &AuditReport, markdown: &mut String) {
    markdown.push_str("\n## Function complexity ranking\n\n");
    let mut functions: Vec<&FunctionMetric> = report.functions.iter().collect();
    functions.sort_by(|left, right| {
        right
            .estimated_complexity
            .cmp(&left.estimated_complexity)
            .then_with(|| left.path.cmp(&right.path))
            .then_with(|| left.line.cmp(&right.line))
    });
    if functions.is_empty() {
        markdown.push_str("_No function bodies found._\n");
    } else {
        markdown.push_str(
            "| File | Line | Function | Estimated complexity | Review status |\n| --- | ---: | --- | ---: | --- |\n",
        );
        for function in functions {
            let status = if function.estimated_complexity >= COMPLEXITY_THRESHOLD {
                "Review hotspot"
            } else {
                "—"
            };
            markdown.push_str(&format!(
                "| `{}` | {} | `{}` | {} | {} |\n",
                markdown_path(&function.path),
                function.line,
                function.name,
                function.estimated_complexity,
                status
            ));
        }
    }
    markdown.push_str("\n> Complexity is a lexical estimate: start at 1 per function, add 1 for each `if`, loop, `&&`, `||`, and `?`, and add one for each `match` arm after the first. Use it to find functions worth simplifying; do not mechanically minimize totals or split clear code into unnecessary helpers. Macros are not expanded; decision-like tokens inside invocations may be counted lexically. Syntax edge cases can make these values differ from AST-based tools.\n");
}

fn append_suppression_findings(report: &AuditReport, markdown: &mut String) {
    markdown.push_str("\n## Hard-blocking lint suppressions\n\n");
    if report.lint_suppressions.is_empty() {
        markdown.push_str("_No supported lint-suppression mechanisms found._\n");
        return;
    }

    markdown.push_str(
        "| File or setting | Line | Mechanism | Lint names | Detail |\n| --- | ---: | --- | --- | --- |\n",
    );
    for finding in &report.lint_suppressions {
        let mechanism = match finding.mechanism {
            SuppressionMechanism::RustAllowAttribute => "Rust `allow` attribute",
            SuppressionMechanism::RustExpectAttribute => "Rust `expect` attribute",
            SuppressionMechanism::CargoLintLevel => "Cargo lint level",
            SuppressionMechanism::RustCompilerFlag => "Rust compiler flag",
        };
        markdown.push_str(&format!(
            "| `{}` | {} | {mechanism} | {} | {} |\n",
            markdown_path(&finding.path),
            finding
                .line
                .map_or_else(|| "—".to_owned(), |line| line.to_string()),
            finding
                .lint_names
                .iter()
                .map(|name| format!("`{}`", name.replace('|', "\\|")))
                .collect::<Vec<_>>()
                .join(", "),
            finding.detail.replace('|', "\\|")
        ));
    }
}

fn append_underscore_bindings(report: &AuditReport, markdown: &mut String) {
    markdown.push_str("\n## Underscore-prefixed binding candidates\n\n");
    if report.underscore_bindings.is_empty() {
        markdown.push_str(
            "_No simple underscore-prefixed function parameters or `let` bindings found._\n",
        );
    } else {
        markdown.push_str(
            "| File | Line | Function | Binding | Occurrences | Assessment |\n| --- | ---: | --- | --- | ---: | --- |\n",
        );
        for binding in &report.underscore_bindings {
            let assessment = if binding.occurrences_in_function == 1 {
                "Likely unused"
            } else {
                "Referenced or ambiguous"
            };
            markdown.push_str(&format!(
                "| `{}` | {} | `{}` | `{}` | {} | {} |\n",
                markdown_path(&binding.path),
                binding.line,
                binding.function.replace('|', "\\|"),
                binding.name.replace('|', "\\|"),
                binding.occurrences_in_function,
                assessment
            ));
        }
    }

    markdown.push_str(
        "\n> Underscore-prefixed names are lexical candidates, not compiler diagnostics. A name seen once in its function is marked likely unused; shadowing, macros, and complex Rust patterns can affect the result.\n",
    );
}

fn append_scan_warnings(report: &AuditReport, markdown: &mut String) {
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
}

pub fn render_summary(report: &AuditReport, report_path: &Path) -> String {
    let total_bytes: u64 = report.files.iter().map(|file| file.bytes).sum();
    let total_lines: usize = report.files.iter().map(|file| file.physical_lines).sum();
    let complexity_hotspots = report
        .functions
        .iter()
        .filter(|function| function.estimated_complexity >= COMPLEXITY_THRESHOLD)
        .count();
    let large_files = report
        .files
        .iter()
        .filter(|file| file.physical_lines > LARGE_FILE_LINE_THRESHOLD)
        .count();
    format!(
        "Margaret audit completed.\n\
         Audit status: {}\n\
         Rust source files discovered: {} ({} measured, {} skipped)\n\
         Source size: {total_bytes} bytes across {total_lines} physical lines\n\
         Functions analyzed: {} ({} complexity hotspots)\n\
         Large-file review hotspots: {large_files}\n\
         Hard-blocking lint suppressions: {}\n\
         Likely unused underscore-prefixed bindings: {}\n\
         Detailed report: {}",
        audit_status(report),
        report.discovered_source_count,
        report.files.len(),
        report.warnings.len(),
        report.functions.len(),
        complexity_hotspots,
        report.lint_suppressions.len(),
        likely_unused_binding_count(report),
        markdown_path(report_path)
    )
}

fn audit_status(report: &AuditReport) -> &'static str {
    if !report.lint_suppressions.is_empty() {
        "BLOCKED"
    } else if !report.warnings.is_empty() {
        "INCOMPLETE"
    } else {
        "CLEAR"
    }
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
        "# Margaret Project Complexity Report\n\nAudit date (UTC): {utc_date}\n\n{}",
        render_markdown(report)
    );
    fs::write(&absolute_path, contents).map_err(|source| AuditError::ReportWrite {
        path: absolute_path,
        source,
    })?;

    Ok(relative_path)
}

fn likely_unused_binding_count(report: &AuditReport) -> usize {
    report
        .underscore_bindings
        .iter()
        .filter(|binding| binding.occurrences_in_function == 1)
        .count()
}

fn markdown_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace('|', "\\|")
}
