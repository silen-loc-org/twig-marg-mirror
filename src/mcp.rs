use std::env;
use std::path::Path;

use rmcp::{
    handler::server::wrapper::Json, model::ErrorData, schemars::JsonSchema, tool, tool_router,
    transport::stdio, ServiceExt,
};
use serde::Serialize;

use crate::report::{render_markdown, render_summary, write_report};
use crate::{
    audit_project, utc_date, AuditReport, FunctionMetric, LintSuppression, ScanWarning,
    SuppressionMechanism, UnderscoreBinding,
};

struct MargaretMcp;

#[tool_router(server_handler)]
impl MargaretMcp {
    #[tool(
        description = "Run Margaret's full audit on the current project. Lint suppressions are blockers; complexity is a maintainability metric, not a score to minimize mechanically."
    )]
    fn audit_project(&self) -> Result<Json<McpAuditResult>, ErrorData> {
        let root = env::current_dir().map_err(internal_error)?;
        let report = audit_project(&root).map_err(internal_error)?;
        let date = utc_date().map_err(internal_error)?;
        let report_path = write_report(&root, &date, &report).map_err(internal_error)?;

        Ok(Json(build_result(&root, &report, &report_path)))
    }
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AuditStatus {
    Clear,
    Blocked,
    Incomplete,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpAuditResult {
    pub project_root: String,
    pub status: AuditStatus,
    pub verification_complete: bool,
    pub discovered_source_count: usize,
    pub blocking_suppressions: Vec<McpSuppression>,
    pub files: Vec<McpFileMetric>,
    pub functions: Vec<McpFunctionMetric>,
    pub underscore_bindings: Vec<McpUnderscoreBinding>,
    pub scan_warnings: Vec<McpWarning>,
    pub complexity: McpComplexitySummary,
    pub summary: String,
    pub report_path: String,
    pub report_markdown: String,
    pub limitations: Vec<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpSuppression {
    pub path: String,
    pub line: Option<usize>,
    pub mechanism: String,
    pub lint_names: Vec<String>,
    pub detail: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpFileMetric {
    pub path: String,
    pub bytes: u64,
    pub physical_lines: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpFunctionMetric {
    pub path: String,
    pub name: String,
    pub line: usize,
    pub estimated_complexity: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpUnderscoreBinding {
    pub path: String,
    pub function: String,
    pub name: String,
    pub line: usize,
    pub occurrences_in_function: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpWarning {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpComplexitySummary {
    pub total: usize,
    pub average: Option<f64>,
    pub maximum: Option<usize>,
}

fn build_result(root: &Path, report: &AuditReport, report_path: &Path) -> McpAuditResult {
    let blocking_suppressions: Vec<_> = report
        .lint_suppressions
        .iter()
        .map(suppression_result)
        .collect();
    let verification_complete = report.warnings.is_empty();
    let status = if !blocking_suppressions.is_empty() {
        AuditStatus::Blocked
    } else if !verification_complete {
        AuditStatus::Incomplete
    } else {
        AuditStatus::Clear
    };
    let complexity_total = report
        .functions
        .iter()
        .map(|function| function.estimated_complexity)
        .sum();
    let complexity_average = (!report.functions.is_empty())
        .then(|| complexity_total as f64 / report.functions.len() as f64);
    let complexity_maximum = report
        .functions
        .iter()
        .map(|function| function.estimated_complexity)
        .max();
    let report_markdown = render_markdown(report);

    McpAuditResult {
        project_root: root.display().to_string(),
        status,
        verification_complete,
        discovered_source_count: report.discovered_source_count,
        blocking_suppressions,
        files: report.files.iter().map(file_metric).collect(),
        functions: report.functions.iter().map(function_metric).collect(),
        underscore_bindings: report
            .underscore_bindings
            .iter()
            .map(underscore_binding)
            .collect(),
        scan_warnings: report.warnings.iter().map(scan_warning).collect(),
        complexity: McpComplexitySummary {
            total: complexity_total,
            average: complexity_average,
            maximum: complexity_maximum,
        },
        summary: render_summary(report, report_path),
        report_path: report_path.to_string_lossy().into_owned(),
        report_markdown,
        limitations: vec![
            "Findings use a lexical scanner, not rustc, Clippy, or a complete Rust parser.".to_owned(),
            "Macros, complex syntax, and name shadowing can make findings incomplete or misleading.".to_owned(),
            "Dynamic suppression behavior from generated source, build scripts, external compiler invocations, or CI-only settings is not inspected.".to_owned(),
            "Parent/global Cargo config is outside the scanned workspace; included Cargo config files make the scan incomplete.".to_owned(),
            "Complexity is an estimate to guide maintainability review, not a pass/fail target.".to_owned(),
        ],
    }
}

fn suppression_result(suppression: &LintSuppression) -> McpSuppression {
    McpSuppression {
        path: suppression.path.to_string_lossy().into_owned(),
        line: suppression.line,
        mechanism: match suppression.mechanism {
            SuppressionMechanism::RustAllowAttribute => "rust_allow_attribute",
            SuppressionMechanism::RustExpectAttribute => "rust_expect_attribute",
            SuppressionMechanism::CargoLintLevel => "cargo_lint_level",
            SuppressionMechanism::RustCompilerFlag => "rust_compiler_flag",
        }
        .to_owned(),
        lint_names: suppression.lint_names.clone(),
        detail: suppression.detail.clone(),
    }
}

fn file_metric(metric: &crate::FileMetric) -> McpFileMetric {
    McpFileMetric {
        path: metric.path.to_string_lossy().into_owned(),
        bytes: metric.bytes,
        physical_lines: metric.physical_lines,
    }
}

fn function_metric(metric: &FunctionMetric) -> McpFunctionMetric {
    McpFunctionMetric {
        path: metric.path.to_string_lossy().into_owned(),
        name: metric.name.clone(),
        line: metric.line,
        estimated_complexity: metric.estimated_complexity,
    }
}

fn underscore_binding(binding: &UnderscoreBinding) -> McpUnderscoreBinding {
    McpUnderscoreBinding {
        path: binding.path.to_string_lossy().into_owned(),
        function: binding.function.clone(),
        name: binding.name.clone(),
        line: binding.line,
        occurrences_in_function: binding.occurrences_in_function,
    }
}

fn scan_warning(warning: &ScanWarning) -> McpWarning {
    McpWarning {
        path: warning.path.to_string_lossy().into_owned(),
        message: warning.message.clone(),
    }
}

fn internal_error(error: impl std::fmt::Display) -> ErrorData {
    ErrorData::internal_error(error.to_string(), None)
}

pub fn serve_stdio() -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("could not start MCP runtime: {error}"))?;

    runtime.block_on(async {
        let service = MargaretMcp
            .serve(stdio())
            .await
            .map_err(|error| format!("could not start MCP stdio server: {error}"))?;
        service
            .waiting()
            .await
            .map(|_| ())
            .map_err(|error| format!("MCP stdio server failed: {error}"))
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use crate::{AuditReport, FileMetric, FunctionMetric};

    use super::{build_result, AuditStatus};

    #[test]
    fn complexity_metrics_do_not_gate_an_audit() {
        let report = AuditReport {
            discovered_source_count: 1,
            files: vec![FileMetric {
                path: PathBuf::from("src/lib.rs"),
                bytes: 80,
                physical_lines: 20,
            }],
            functions: vec![FunctionMetric {
                path: PathBuf::from("src/lib.rs"),
                name: "branchy".to_owned(),
                line: 1,
                estimated_complexity: 47,
            }],
            ..AuditReport::default()
        };

        let result = build_result(Path::new("/project"), &report, Path::new("report.md"));

        assert!(matches!(result.status, AuditStatus::Clear));
        assert_eq!(result.complexity.total, 47);
        assert_eq!(result.complexity.average, Some(47.0));
        assert_eq!(result.complexity.maximum, Some(47));
    }
}
