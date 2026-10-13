use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

mod analyze;
mod discover;
mod lexer;
pub mod report;

pub const COMPLEXITY_THRESHOLD: usize = 10;
pub const LARGE_FILE_LINE_THRESHOLD: usize = 500;

#[derive(Debug, Default)]
pub struct AuditReport {
    pub discovered_source_count: usize,
    pub files: Vec<FileMetric>,
    pub functions: Vec<FunctionMetric>,
    pub lint_suppressions: Vec<LintSuppression>,
    pub underscore_bindings: Vec<UnderscoreBinding>,
    pub warnings: Vec<ScanWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMetric {
    pub path: PathBuf,
    pub bytes: u64,
    pub physical_lines: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionMetric {
    pub path: PathBuf,
    pub name: String,
    pub line: usize,
    pub estimated_complexity: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanWarning {
    pub path: PathBuf,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LintAttributeKind {
    Allow,
    Expect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintSuppression {
    pub path: PathBuf,
    pub line: usize,
    pub kind: LintAttributeKind,
    pub lint_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnderscoreBinding {
    pub path: PathBuf,
    pub function: String,
    pub name: String,
    pub line: usize,
    pub occurrences_in_function: usize,
}

#[derive(Debug)]
pub enum AuditError {
    Discovery {
        path: PathBuf,
        source: std::io::Error,
    },
    ReportWrite {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for AuditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Discovery { path, source } => {
                write!(
                    formatter,
                    "could not discover sources under {}: {source}",
                    path.display()
                )
            }
            Self::ReportWrite { path, source } => {
                write!(
                    formatter,
                    "could not write report {}: {source}",
                    path.display()
                )
            }
        }
    }
}

impl Error for AuditError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Discovery { source, .. } | Self::ReportWrite { source, .. } => Some(source),
        }
    }
}

pub fn audit_project(root: &Path) -> Result<AuditReport, AuditError> {
    let source_paths = discover::discover_sources(root)?;
    let mut report = AuditReport {
        discovered_source_count: source_paths.len(),
        ..AuditReport::default()
    };

    for relative_path in source_paths {
        let absolute_path = root.join(&relative_path);
        match fs::read_to_string(&absolute_path) {
            Ok(source) => {
                let analysis = analyze::analyze_source(&relative_path, &source);
                report.files.push(analysis.metric);
                report.functions.extend(analysis.functions);
                report.lint_suppressions.extend(analysis.lint_suppressions);
                report
                    .underscore_bindings
                    .extend(analysis.underscore_bindings);
            }
            Err(error) => report.warnings.push(ScanWarning {
                path: relative_path,
                message: error.to_string(),
            }),
        }
    }

    Ok(report)
}

pub(crate) fn physical_line_count(source: &str) -> usize {
    let newline_count = source.bytes().filter(|byte| *byte == b'\n').count();
    if source.is_empty() || source.ends_with('\n') {
        newline_count
    } else {
        newline_count + 1
    }
}

#[cfg(test)]
mod tests {
    use super::physical_line_count;

    #[test]
    fn physical_lines_count_newlines_and_final_unterminated_line() {
        assert_eq!(physical_line_count(""), 0);
        assert_eq!(physical_line_count("\n"), 1);
        assert_eq!(physical_line_count("first\nsecond\n"), 2);
        assert_eq!(physical_line_count("first\nsecond"), 2);
    }
}
