use std::env;
use std::path::Path;

use rmcp::{
    handler::server::wrapper::Json, model::ErrorData, schemars::JsonSchema, tool, tool_router,
    transport::stdio, ServiceExt,
};
use serde::Serialize;

use crate::report::{render_markdown, write_report};
use crate::{audit_project, utc_date, AuditReport};

struct MargaretMcp;

#[tool_router(server_handler)]
impl MargaretMcp {
    #[tool(
        description = "Measure Rust source file sizes in bytes and physical lines, and write a Markdown report."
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
pub struct McpAuditResult {
    pub project_root: String,
    pub discovered_source_count: usize,
    pub files: Vec<McpFileMetric>,
    pub total_bytes: u64,
    pub total_physical_lines: usize,
    pub scan_warnings: Vec<McpWarning>,
    pub verification_complete: bool,
    pub report_path: String,
    pub report_markdown: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpFileMetric {
    pub path: String,
    pub bytes: u64,
    pub physical_lines: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct McpWarning {
    pub path: String,
    pub message: String,
}

fn build_result(root: &Path, report: &AuditReport, report_path: &Path) -> McpAuditResult {
    McpAuditResult {
        project_root: root.display().to_string(),
        discovered_source_count: report.discovered_source_count,
        files: report
            .files
            .iter()
            .map(|metric| McpFileMetric {
                path: metric.path.to_string_lossy().into_owned(),
                bytes: metric.bytes,
                physical_lines: metric.physical_lines,
            })
            .collect(),
        total_bytes: report.files.iter().map(|file| file.bytes).sum(),
        total_physical_lines: report.files.iter().map(|file| file.physical_lines).sum(),
        scan_warnings: report
            .warnings
            .iter()
            .map(|warning| McpWarning {
                path: warning.path.to_string_lossy().into_owned(),
                message: warning.message.clone(),
            })
            .collect(),
        verification_complete: report.warnings.is_empty(),
        report_path: report_path.to_string_lossy().into_owned(),
        report_markdown: render_markdown(report),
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
