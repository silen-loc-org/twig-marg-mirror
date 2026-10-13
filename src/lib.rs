use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

mod analyze;
mod config;
mod discover;
mod lexer;
pub mod mcp;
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
pub enum SuppressionMechanism {
    RustAllowAttribute,
    RustExpectAttribute,
    CargoLintLevel,
    RustCompilerFlag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintSuppression {
    pub path: PathBuf,
    pub line: Option<usize>,
    pub mechanism: SuppressionMechanism,
    pub lint_names: Vec<String>,
    pub detail: String,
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

    let config_analysis = config::analyze_project_config(root)?;
    report
        .lint_suppressions
        .extend(config_analysis.suppressions);
    report.warnings.extend(config_analysis.warnings);

    Ok(report)
}

pub fn utc_date() -> Result<String, String> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?;
    Ok(utc_date_from_epoch_days(duration.as_secs() / 86_400))
}

fn utc_date_from_epoch_days(epoch_days: u64) -> String {
    let shifted_days = epoch_days as i64 + 719_468;
    let era = (if shifted_days >= 0 {
        shifted_days
    } else {
        shifted_days - 146_096
    }) / 146_097;
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}")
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
    use super::{physical_line_count, utc_date_from_epoch_days};

    #[test]
    fn physical_lines_count_newlines_and_final_unterminated_line() {
        assert_eq!(physical_line_count(""), 0);
        assert_eq!(physical_line_count("\n"), 1);
        assert_eq!(physical_line_count("first\nsecond\n"), 2);
        assert_eq!(physical_line_count("first\nsecond"), 2);
    }

    #[test]
    fn utc_date_formats_epoch_day() {
        assert_eq!(utc_date_from_epoch_days(0), "1970-01-01");
    }

    #[test]
    fn utc_date_handles_leap_day() {
        assert_eq!(utc_date_from_epoch_days(11_016), "2000-02-29");
    }
}
