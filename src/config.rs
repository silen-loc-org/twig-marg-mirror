use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::discover_project_configs;
use crate::{AuditError, LintSuppression, ScanWarning, SuppressionMechanism};

#[derive(Debug, Default)]
pub(crate) struct ConfigAnalysis {
    pub suppressions: Vec<LintSuppression>,
    pub warnings: Vec<ScanWarning>,
}

pub(crate) fn analyze_project_config(root: &Path) -> Result<ConfigAnalysis, AuditError> {
    let config_paths = discover_project_configs(root)?;
    let mut analysis = ConfigAnalysis::default();

    for relative_path in config_paths {
        let absolute_path = root.join(&relative_path);
        let source = match fs::read_to_string(&absolute_path) {
            Ok(source) => source,
            Err(error) => {
                analysis.warnings.push(ScanWarning {
                    path: relative_path,
                    message: format!("could not read lint configuration: {error}"),
                });
                continue;
            }
        };

        match relative_path.file_name().and_then(|name| name.to_str()) {
            Some("Cargo.toml") => analyze_manifest(&relative_path, &source, &mut analysis),
            Some("config" | "config.toml") => {
                analyze_cargo_config(&relative_path, &source, &mut analysis)
            }
            _ => {}
        }
    }

    for (variable, separator) in [
        ("RUSTFLAGS", ' '),
        ("RUSTDOCFLAGS", ' '),
        ("CARGO_ENCODED_RUSTFLAGS", '\u{1f}'),
    ] {
        let path = PathBuf::from(format!("<environment:{variable}>"));
        match std::env::var(variable) {
            Ok(value) => {
                let flags: Vec<_> = value
                    .split(separator)
                    .filter(|flag| !flag.is_empty())
                    .map(str::to_owned)
                    .collect();
                analysis
                    .suppressions
                    .extend(parse_rust_flags(&path, &flags));
            }
            Err(std::env::VarError::NotUnicode(_)) => analysis.warnings.push(ScanWarning {
                path,
                message: "lint flags are not valid Unicode and could not be inspected".to_owned(),
            }),
            Err(std::env::VarError::NotPresent) => {}
        }
    }

    Ok(analysis)
}

fn analyze_manifest(path: &Path, source: &str, analysis: &mut ConfigAnalysis) {
    let manifest: toml::Value = match toml::from_str(source) {
        Ok(manifest) => manifest,
        Err(error) => {
            analysis.warnings.push(ScanWarning {
                path: path.to_path_buf(),
                message: format!("could not parse Cargo lint configuration: {error}"),
            });
            return;
        }
    };

    if let Some(lints) = manifest.get("lints") {
        collect_allowed_lint_levels(path, lints, "lints", &mut analysis.suppressions);
    }
    if let Some(lints) = manifest
        .get("workspace")
        .and_then(|value| value.get("lints"))
    {
        collect_allowed_lint_levels(path, lints, "workspace.lints", &mut analysis.suppressions);
    }
}

fn collect_allowed_lint_levels(
    path: &Path,
    value: &toml::Value,
    setting: &str,
    suppressions: &mut Vec<LintSuppression>,
) {
    match value {
        toml::Value::String(level) if level.eq_ignore_ascii_case("allow") => {
            suppressions.push(config_suppression(
                path,
                SuppressionMechanism::CargoLintLevel,
                vec![setting.to_owned()],
                format!("Cargo lint level `{setting}` is set to `allow`"),
            ));
        }
        toml::Value::Table(table) => {
            if table
                .get("level")
                .and_then(toml::Value::as_str)
                .is_some_and(|level| level.eq_ignore_ascii_case("allow"))
            {
                suppressions.push(config_suppression(
                    path,
                    SuppressionMechanism::CargoLintLevel,
                    vec![setting.to_owned()],
                    format!("Cargo lint level `{setting}` is set to `allow`"),
                ));
            } else {
                for (name, child) in table {
                    collect_allowed_lint_levels(
                        path,
                        child,
                        &format!("{setting}.{name}"),
                        suppressions,
                    );
                }
            }
        }
        toml::Value::Array(values) => {
            for (index, child) in values.iter().enumerate() {
                collect_allowed_lint_levels(
                    path,
                    child,
                    &format!("{setting}[{index}]"),
                    suppressions,
                );
            }
        }
        _ => {}
    }
}

fn analyze_cargo_config(path: &Path, source: &str, analysis: &mut ConfigAnalysis) {
    let config: toml::Value = match toml::from_str(source) {
        Ok(config) => config,
        Err(error) => {
            analysis.warnings.push(ScanWarning {
                path: path.to_path_buf(),
                message: format!("could not parse Cargo compiler flags: {error}"),
            });
            return;
        }
    };

    if config.get("include").is_some() {
        analysis.warnings.push(ScanWarning {
            path: path.to_path_buf(),
            message: "included Cargo configuration files are not scanned".to_owned(),
        });
    }

    if let Some(build) = config.get("build") {
        analyze_flag_table(path, build, "build", analysis);
    }
    if let Some(targets) = config.get("target") {
        if let Some(targets) = targets.as_table() {
            for (target, settings) in targets {
                analyze_flag_table(path, settings, &format!("target.{target}"), analysis);
            }
        } else {
            analysis.warnings.push(ScanWarning {
                path: path.to_path_buf(),
                message: "Cargo `target` compiler configuration is not a table".to_owned(),
            });
        }
    }
}

fn analyze_flag_table(
    path: &Path,
    table: &toml::Value,
    scope: &str,
    analysis: &mut ConfigAnalysis,
) {
    let Some(table) = table.as_table() else {
        analysis.warnings.push(ScanWarning {
            path: path.to_path_buf(),
            message: format!("Cargo `{scope}` compiler configuration is not a table"),
        });
        return;
    };

    for name in ["rustflags", "rustdocflags"] {
        let Some(value) = table.get(name) else {
            continue;
        };
        let flags: Vec<String> = match value {
            toml::Value::Array(values) => {
                let mut flags = Vec::with_capacity(values.len());
                for value in values {
                    if let Some(flag) = value.as_str() {
                        flags.push(flag.to_owned());
                    } else {
                        analysis.warnings.push(ScanWarning {
                            path: path.to_path_buf(),
                            message: format!(
                                "Cargo `{scope}.{name}` contains a non-string flag value"
                            ),
                        });
                        flags.clear();
                        break;
                    }
                }
                if flags.is_empty() && !values.is_empty() {
                    continue;
                }
                flags
            }
            toml::Value::String(value) => value.split_whitespace().map(str::to_owned).collect(),
            _ => {
                analysis.warnings.push(ScanWarning {
                    path: path.to_path_buf(),
                    message: format!("Cargo `{scope}.{name}` is not a string or string array"),
                });
                continue;
            }
        };
        analysis.suppressions.extend(parse_rust_flags(path, &flags));
    }
}

pub(crate) fn parse_rust_flags(path: &Path, flags: &[String]) -> Vec<LintSuppression> {
    let mut suppressions = Vec::new();
    let mut index = 0;
    while index < flags.len() {
        if let Some((lint_names, detail, consumed)) = parse_rust_flag_at(flags, index) {
            suppressions.push(config_suppression(
                path,
                SuppressionMechanism::RustCompilerFlag,
                lint_names,
                detail,
            ));
            index += consumed;
        } else {
            index += 1;
        }
    }
    suppressions
}

fn parse_rust_flag_at(flags: &[String], index: usize) -> Option<(Vec<String>, String, usize)> {
    let flag = flags.get(index)?;
    parse_separated_rust_flag(flags, index, flag).or_else(|| parse_inline_rust_flag(flag))
}

fn parse_separated_rust_flag(
    flags: &[String],
    index: usize,
    flag: &str,
) -> Option<(Vec<String>, String, usize)> {
    match flag {
        "-A" | "--allow" => flags
            .get(index + 1)
            .filter(|value| !value.starts_with('-'))
            .map(|value| {
                (
                    vec![value.clone()],
                    format!("Rust flag `{flag} {value}`"),
                    2,
                )
            }),
        "--cap-lints" => flags
            .get(index + 1)
            .filter(|level| level.eq_ignore_ascii_case("allow"))
            .map(|level| {
                (
                    vec!["all lints".to_owned()],
                    format!("Rust flag `--cap-lints {level}`"),
                    2,
                )
            }),
        _ => None,
    }
}

fn parse_inline_rust_flag(flag: &str) -> Option<(Vec<String>, String, usize)> {
    if let Some(lint) = flag.strip_prefix("--allow=") {
        return (!lint.is_empty())
            .then(|| (vec![lint.to_owned()], format!("Rust flag `{flag}`"), 1));
    }
    if let Some(level) = flag.strip_prefix("--cap-lints=") {
        return level.eq_ignore_ascii_case("allow").then(|| {
            (
                vec!["all lints".to_owned()],
                format!("Rust flag `{flag}`"),
                1,
            )
        });
    }
    flag.strip_prefix("-A")
        .filter(|lint| !lint.is_empty())
        .map(|lint| (vec![lint.to_owned()], format!("Rust flag `{flag}`"), 1))
}

fn config_suppression(
    path: &Path,
    mechanism: SuppressionMechanism,
    lint_names: Vec<String>,
    detail: String,
) -> LintSuppression {
    LintSuppression {
        path: path.to_path_buf(),
        line: None,
        mechanism,
        lint_names,
        detail,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{analyze_cargo_config, analyze_manifest, parse_rust_flags, ConfigAnalysis};
    use crate::SuppressionMechanism;

    #[test]
    fn cargo_manifest_allow_levels_are_hard_blockers() {
        let mut analysis = ConfigAnalysis::default();
        let manifest = r#"
            [lints.clippy]
            all = "allow"
            unwrap_used = { level = "allow", priority = -1 }

            [workspace.lints.rust]
            warnings = "allow"
        "#;

        analyze_manifest(Path::new("Cargo.toml"), manifest, &mut analysis);

        assert_eq!(analysis.suppressions.len(), 3);
        assert!(analysis
            .suppressions
            .iter()
            .all(|finding| { finding.mechanism == SuppressionMechanism::CargoLintLevel }));
        assert!(analysis.suppressions[0].detail.contains("lints.clippy.all"));
        assert!(analysis.suppressions[1]
            .detail
            .contains("lints.clippy.unwrap_used"));
        assert!(analysis.suppressions[2]
            .detail
            .contains("workspace.lints.rust.warnings"));
    }

    #[test]
    fn cargo_rustflags_and_cap_lints_are_hard_blockers() {
        let mut analysis = ConfigAnalysis::default();
        analyze_cargo_config(
            Path::new(".cargo/config.toml"),
            r#"[build]
rustflags = ["-Aclippy::all", "--cap-lints", "allow"]
rustdocflags = ["--allow=warnings"]

[target.'cfg(unix)']
rustflags = ["-Adead_code"]
"#,
            &mut analysis,
        );

        assert_eq!(analysis.suppressions.len(), 4);
        assert!(analysis
            .suppressions
            .iter()
            .all(|finding| { finding.mechanism == SuppressionMechanism::RustCompilerFlag }));
        assert!(analysis.warnings.is_empty());
    }

    #[test]
    fn malformed_rustflags_array_warns_instead_of_reporting_clear() {
        let mut analysis = ConfigAnalysis::default();
        analyze_cargo_config(
            Path::new(".cargo/config.toml"),
            "[build]\nrustflags = [\"-A\", 7]\n",
            &mut analysis,
        );

        assert!(analysis.suppressions.is_empty());
        assert_eq!(analysis.warnings.len(), 1);
        assert!(analysis.warnings[0].message.contains("non-string"));
    }

    #[test]
    fn included_cargo_configuration_prevents_a_clear_scan() {
        let mut analysis = ConfigAnalysis::default();
        analyze_cargo_config(
            Path::new(".cargo/config.toml"),
            "include = [\"extra-lints.toml\"]\n",
            &mut analysis,
        );

        assert!(analysis.suppressions.is_empty());
        assert_eq!(analysis.warnings.len(), 1);
        assert!(analysis.warnings[0].message.contains("included Cargo"));
    }

    #[test]
    fn compiler_flag_parser_handles_separated_and_inline_forms() {
        let flags = [
            "-A".to_owned(),
            "warnings".to_owned(),
            "--allow=dead_code".to_owned(),
            "-Aclippy::all".to_owned(),
            "--cap-lints=allow".to_owned(),
        ];

        let suppressions = parse_rust_flags(Path::new("<environment:RUSTFLAGS>"), &flags);

        assert_eq!(suppressions.len(), 4);
        assert_eq!(suppressions[0].lint_names, ["warnings"]);
        assert_eq!(suppressions[1].lint_names, ["dead_code"]);
        assert_eq!(suppressions[2].lint_names, ["clippy::all"]);
        assert_eq!(suppressions[3].lint_names, ["all lints"]);
    }

    #[test]
    fn malformed_manifest_is_reported_as_an_incomplete_scan_warning() {
        let mut analysis = ConfigAnalysis::default();

        analyze_manifest(
            Path::new("Cargo.toml"),
            "[lints.clippy\nall = \"allow\"",
            &mut analysis,
        );

        assert!(analysis.suppressions.is_empty());
        assert_eq!(analysis.warnings.len(), 1);
        assert!(analysis.warnings[0].message.contains("could not parse"));
    }
}
