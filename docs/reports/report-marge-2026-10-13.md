# Margaret Project Complexity Report

Audit date (UTC): 2026-10-13

## Project summary

- Audit status: **CLEAR**
- Rust source files discovered: 10
- Files measured: 10
- Files skipped with read warnings: 0
- Total source size: 104098 bytes
- Total physical lines: 3116
- Functions analyzed: 141
- Average estimated function complexity: 3.2
- Maximum estimated function complexity: 17
- Complexity review hotspots (>= 10): 11
- Large-file review hotspots (> 500 physical lines): 1
- Hard-blocking lint suppressions: 0
- Likely unused underscore-prefixed bindings: 0

## Review thresholds

- Function hotspot: estimated complexity of 10 or higher.
- Large file: more than 500 physical lines.

## Rust source file inventory

| File | Bytes | Physical lines | Review status |
| --- | ---: | ---: | --- |
| `src/analyze.rs` | 21102 | 638 | Large file |
| `tests/mcp.rs` | 14885 | 439 | — |
| `src/config.rs` | 14422 | 438 | — |
| `src/lexer.rs` | 11128 | 360 | — |
| `tests/cli.rs` | 12369 | 329 | — |
| `src/report.rs` | 11702 | 315 | — |
| `src/mcp.rs` | 8890 | 271 | — |
| `src/lib.rs` | 5841 | 207 | — |
| `src/discover.rs` | 2577 | 82 | — |
| `src/main.rs` | 1182 | 37 | — |

## Function complexity ranking

| File | Line | Function | Estimated complexity | Review status |
| --- | ---: | --- | ---: | --- |
| `src/analyze.rs` | 302 | `find_function_body` | 17 | Review hotspot |
| `src/analyze.rs` | 217 | `find_match_body_open` | 16 | Review hotspot |
| `src/analyze.rs` | 454 | `split_top_level_commas` | 16 | Review hotspot |
| `src/lexer.rs` | 39 | `run` | 13 | Review hotspot |
| `src/analyze.rs` | 52 | `find_lint_suppressions` | 12 | Review hotspot |
| `src/analyze.rs` | 186 | `estimate_complexity` | 12 | Review hotspot |
| `src/analyze.rs` | 253 | `count_match_arms` | 12 | Review hotspot |
| `src/analyze.rs` | 338 | `find_underscore_bindings` | 11 | Review hotspot |
| `src/discover.rs` | 28 | `walk_directory` | 11 | Review hotspot |
| `src/lexer.rs` | 216 | `has_character_literal_end` | 11 | Review hotspot |
| `src/analyze.rs` | 284 | `find_parameter_open` | 10 | Review hotspot |
| `src/config.rs` | 13 | `analyze_project_config` | 9 | — |
| `src/analyze.rs` | 118 | `parse_lint_names` | 8 | — |
| `src/analyze.rs` | 495 | `matching_delimiter` | 8 | — |
| `src/config.rs` | 90 | `collect_allowed_lint_levels` | 8 | — |
| `src/config.rs` | 178 | `analyze_flag_table` | 8 | — |
| `src/analyze.rs` | 390 | `simple_let_binding` | 7 | — |
| `src/config.rs` | 142 | `analyze_cargo_config` | 7 | — |
| `src/lexer.rs` | 270 | `read_punctuation` | 7 | — |
| `src/report.rs` | 150 | `append_suppression_findings` | 7 | — |
| `src/discover.rs` | 64 | `is_selected_file` | 6 | — |
| `src/lexer.rs` | 164 | `read_raw_string` | 6 | — |
| `src/lexer.rs` | 203 | `read_quoted_contents` | 6 | — |
| `src/lexer.rs` | 241 | `read_identifier` | 6 | — |
| `src/report.rs` | 80 | `append_file_inventory` | 6 | — |
| `src/report.rs` | 115 | `append_function_ranking` | 6 | — |
| `src/analyze.rs` | 152 | `find_functions` | 5 | — |
| `src/config.rs` | 285 | `parse_inline_rust_flag` | 5 | — |
| `src/lexer.rs` | 123 | `skip_block_comment` | 5 | — |
| `src/lexer.rs` | 143 | `raw_string_prefix` | 5 | — |
| `src/lib.rs` | 115 | `audit_project` | 5 | — |
| `src/main.rs` | 28 | `run_cli` | 5 | — |
| `src/mcp.rs` | 23 | `audit_project` | 5 | — |
| `src/analyze.rs` | 377 | `simple_parameter_name` | 4 | — |
| `src/analyze.rs` | 441 | `inside_nested_function` | 4 | — |
| `src/config.rs` | 67 | `analyze_manifest` | 4 | — |
| `src/lexer.rs` | 259 | `read_number` | 4 | — |
| `src/main.rs` | 14 | `run` | 4 | — |
| `src/mcp.rs` | 105 | `build_result` | 4 | — |
| `src/mcp.rs` | 165 | `suppression_result` | 4 | — |
| `src/report.rs` | 184 | `append_underscore_bindings` | 4 | — |
| `tests/mcp.rs` | 368 | `run_mcp_with_environment` | 4 | — |
| `src/analyze.rs` | 409 | `is_underscore_identifier` | 3 | — |
| `src/analyze.rs` | 415 | `make_binding` | 3 | — |
| `src/config.rs` | 231 | `parse_rust_flags` | 3 | — |
| `src/config.rs` | 250 | `parse_rust_flag_at` | 3 | — |
| `src/config.rs` | 255 | `parse_separated_rust_flag` | 3 | — |
| `src/lexer.rs` | 117 | `skip_line_comment` | 3 | — |
| `src/lib.rs` | 157 | `utc_date_from_epoch_days` | 3 | — |
| `src/lib.rs` | 177 | `physical_line_count` | 3 | — |
| `src/mcp.rs` | 219 | `serve_stdio` | 3 | — |
| `src/report.rs` | 19 | `render_project_summary` | 3 | — |
| `src/report.rs` | 217 | `append_scan_warnings` | 3 | — |
| `src/report.rs` | 265 | `audit_status` | 3 | — |
| `src/report.rs` | 275 | `write_report` | 3 | — |
| `tests/mcp.rs` | 121 | `response` | 3 | — |
| `src/analyze.rs` | 516 | `is_punctuation` | 2 | — |
| `src/discover.rs` | 21 | `discover_files` | 2 | — |
| `src/lexer.rs` | 87 | `advance` | 2 | — |
| `src/lexer.rs` | 108 | `push_punctuation` | 2 | — |
| `src/lexer.rs` | 287 | `is_identifier_start` | 2 | — |
| `src/lexer.rs` | 291 | `is_identifier_continue` | 2 | — |
| `src/lexer.rs` | 342 | `tokenizer_handles_byte_raw_strings_escaped_chars_and_unicode_identifiers` | 2 | — |
| `src/lib.rs` | 87 | `fmt` | 2 | — |
| `src/lib.rs` | 150 | `utc_date` | 2 | — |
| `src/main.rs` | 7 | `main` | 2 | — |
| `tests/mcp.rs` | 98 | `finish` | 2 | — |
| `tests/mcp.rs` | 140 | `drop` | 2 | — |
| `src/analyze.rs` | 25 | `analyze_source` | 1 | — |
| `src/analyze.rs` | 530 | `lint_attributes_report_allow_expect_and_cfg_attr` | 1 | — |
| `src/analyze.rs` | 560 | `underscore_bindings_distinguish_single_and_multiple_occurrences` | 1 | — |
| `src/analyze.rs` | 591 | `complexity_counts_control_flow_logical_operators_question_and_match_arms` | 1 | — |
| `src/analyze.rs` | 617 | `complexity_excludes_nested_function_bodies` | 1 | — |
| `src/config.rs` | 304 | `config_suppression` | 1 | — |
| `src/config.rs` | 327 | `cargo_manifest_allow_levels_are_hard_blockers` | 1 | — |
| `src/config.rs` | 355 | `cargo_rustflags_and_cap_lints_are_hard_blockers` | 1 | — |
| `src/config.rs` | 378 | `malformed_rustflags_array_warns_instead_of_reporting_clear` | 1 | — |
| `src/config.rs` | 392 | `included_cargo_configuration_prevents_a_clear_scan` | 1 | — |
| `src/config.rs` | 406 | `compiler_flag_parser_handles_separated_and_inline_forms` | 1 | — |
| `src/config.rs` | 425 | `malformed_manifest_is_reported_as_an_incomplete_scan_warning` | 1 | — |
| `src/discover.rs` | 7 | `discover_sources` | 1 | — |
| `src/discover.rs` | 11 | `discover_project_configs` | 1 | — |
| `src/lexer.rs` | 16 | `tokenize` | 1 | — |
| `src/lexer.rs` | 29 | `new` | 1 | — |
| `src/lexer.rs` | 72 | `current` | 1 | — |
| `src/lexer.rs` | 76 | `peek` | 1 | — |
| `src/lexer.rs` | 80 | `starts_with` | 1 | — |
| `src/lexer.rs` | 99 | `push_token` | 1 | — |
| `src/lexer.rs` | 187 | `read_prefixed_quoted_literal` | 1 | — |
| `src/lexer.rs` | 196 | `read_quoted_literal` | 1 | — |
| `src/lexer.rs` | 301 | `tokenizer_ignores_comments_and_string_contents` | 1 | — |
| `src/lexer.rs` | 331 | `tokenizer_keeps_lifetimes_and_combines_analysis_operators` | 1 | — |
| `src/lib.rs` | 108 | `source` | 1 | — |
| `src/lib.rs` | 191 | `physical_lines_count_newlines_and_final_unterminated_line` | 1 | — |
| `src/lib.rs` | 199 | `utc_date_formats_epoch_day` | 1 | — |
| `src/lib.rs` | 204 | `utc_date_handles_leap_day` | 1 | — |
| `src/mcp.rs` | 181 | `file_metric` | 1 | — |
| `src/mcp.rs` | 189 | `function_metric` | 1 | — |
| `src/mcp.rs` | 198 | `underscore_binding` | 1 | — |
| `src/mcp.rs` | 208 | `scan_warning` | 1 | — |
| `src/mcp.rs` | 215 | `internal_error` | 1 | — |
| `src/mcp.rs` | 247 | `complexity_metrics_do_not_gate_an_audit` | 1 | — |
| `src/report.rs` | 9 | `render_markdown` | 1 | — |
| `src/report.rs` | 230 | `render_summary` | 1 | — |
| `src/report.rs` | 303 | `likely_unused_binding_count` | 1 | — |
| `src/report.rs` | 311 | `markdown_path` | 1 | — |
| `tests/cli.rs` | 11 | `new` | 1 | — |
| `tests/cli.rs` | 22 | `path` | 1 | — |
| `tests/cli.rs` | 26 | `run` | 1 | — |
| `tests/cli.rs` | 34 | `write_source` | 1 | — |
| `tests/cli.rs` | 46 | `drop` | 1 | — |
| `tests/cli.rs` | 52 | `cli_writes_a_dated_report_and_prints_project_totals` | 1 | — |
| `tests/cli.rs` | 104 | `cli_reports_lint_suppressions_and_underscore_binding_candidates` | 1 | — |
| `tests/cli.rs` | 157 | `audit_measures_utf8_bytes_and_physical_lines` | 1 | — |
| `tests/cli.rs` | 171 | `cli_ranks_function_complexity_and_flags_threshold_boundaries` | 1 | — |
| `tests/cli.rs` | 220 | `audit_discovers_sorted_rust_files_and_skips_build_and_git_directories` | 1 | — |
| `tests/cli.rs` | 239 | `cli_continues_after_an_invalid_utf8_source_file` | 1 | — |
| `tests/cli.rs` | 261 | `cli_returns_an_error_when_the_report_directory_cannot_be_created` | 1 | — |
| `tests/cli.rs` | 275 | `audit_returns_a_discovery_error_for_a_missing_root` | 1 | — |
| `tests/cli.rs` | 286 | `audit_does_not_follow_symlinked_files_or_directories` | 1 | — |
| `tests/cli.rs` | 307 | `cli_rejects_unexpected_arguments` | 1 | — |
| `tests/cli.rs` | 319 | `workspace_contains_no_lint_suppression_attributes_or_levels` | 1 | — |
| `tests/mcp.rs` | 17 | `new` | 1 | — |
| `tests/mcp.rs` | 28 | `path` | 1 | — |
| `tests/mcp.rs` | 32 | `write_source` | 1 | — |
| `tests/mcp.rs` | 39 | `write_file` | 1 | — |
| `tests/mcp.rs` | 48 | `drop` | 1 | — |
| `tests/mcp.rs` | 54 | `start` | 1 | — |
| `tests/mcp.rs` | 84 | `audit` | 1 | — |
| `tests/mcp.rs` | 114 | `send` | 1 | — |
| `tests/mcp.rs` | 149 | `mcp_stdio_advertises_and_calls_the_audit_tool` | 1 | — |
| `tests/mcp.rs` | 183 | `mcp_audit_reruns_and_replaces_the_dated_report` | 1 | — |
| `tests/mcp.rs` | 206 | `mcp_marks_all_rust_allow_and_expect_attributes_as_blockers` | 1 | — |
| `tests/mcp.rs` | 236 | `mcp_blocks_cargo_lint_levels_and_compiler_flags` | 1 | — |
| `tests/mcp.rs` | 278 | `mcp_treats_malformed_config_as_incomplete_and_visible_rustflags_as_blocking` | 1 | — |
| `tests/mcp.rs` | 333 | `mcp_treats_unreadable_sources_as_incomplete_even_with_blockers` | 1 | — |
| `tests/mcp.rs` | 348 | `run_mcp` | 1 | — |
| `tests/mcp.rs` | 352 | `run_mcp_with_rustflags` | 1 | — |
| `tests/mcp.rs` | 360 | `run_mcp_with_encoded_rustflags` | 1 | — |
| `tests/mcp.rs` | 428 | `result_for_call` | 1 | — |
| `tests/mcp.rs` | 437 | `send_request` | 1 | — |

> Complexity is a lexical estimate: start at 1 per function, add 1 for each `if`, loop, `&&`, `||`, and `?`, and add one for each `match` arm after the first. Use it to find functions worth simplifying; do not mechanically minimize totals or split clear code into unnecessary helpers. Macros are not expanded; decision-like tokens inside invocations may be counted lexically. Syntax edge cases can make these values differ from AST-based tools.

## Hard-blocking lint suppressions

_No supported lint-suppression mechanisms found._

## Underscore-prefixed binding candidates

_No simple underscore-prefixed function parameters or `let` bindings found._

> Underscore-prefixed names are lexical candidates, not compiler diagnostics. A name seen once in its function is marked likely unused; shadowing, macros, and complex Rust patterns can affect the result.
