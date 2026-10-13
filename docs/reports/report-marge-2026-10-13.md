# Margaret Project Complexity Report

Audit date (UTC): 2026-10-13

## Project summary

- Rust source files discovered: 7
- Files measured: 7
- Files skipped with read warnings: 0
- Total source size: 61424 bytes
- Total physical lines: 1849
- Functions analyzed: 79
- Average estimated function complexity: 4.1
- Maximum estimated function complexity: 21
- Complexity review hotspots (>= 10): 12
- Large-file review hotspots (> 500 physical lines): 1
- Allowed/expected lint attributes: 0
- Likely unused underscore-prefixed bindings: 1

## Review thresholds

- Function hotspot: estimated complexity of 10 or higher.
- Large file: more than 500 physical lines.

## Rust source file inventory

| File | Bytes | Physical lines | Review status |
| --- | ---: | ---: | --- |
| `src/analyze.rs` | 20271 | 617 | Large file |
| `src/lexer.rs` | 11128 | 360 | — |
| `tests/cli.rs` | 11936 | 315 | — |
| `src/report.rs` | 10147 | 273 | — |
| `src/lib.rs` | 4157 | 158 | — |
| `src/main.rs` | 2311 | 75 | — |
| `src/discover.rs` | 1474 | 51 | — |

## Function complexity ranking

| File | Line | Function | Estimated complexity | Review status |
| --- | ---: | --- | ---: | --- |
| `src/report.rs` | 9 | `render_markdown` | 21 | Review hotspot |
| `src/analyze.rs` | 307 | `find_function_body` | 17 | Review hotspot |
| `src/analyze.rs` | 222 | `find_match_body_open` | 16 | Review hotspot |
| `src/analyze.rs` | 459 | `split_top_level_commas` | 16 | Review hotspot |
| `src/analyze.rs` | 185 | `estimate_complexity` | 14 | Review hotspot |
| `src/lexer.rs` | 39 | `run` | 13 | Review hotspot |
| `src/analyze.rs` | 52 | `find_lint_suppressions` | 12 | Review hotspot |
| `src/analyze.rs` | 258 | `count_match_arms` | 12 | Review hotspot |
| `src/analyze.rs` | 343 | `find_underscore_bindings` | 11 | Review hotspot |
| `src/discover.rs` | 14 | `walk_directory` | 11 | Review hotspot |
| `src/lexer.rs` | 216 | `has_character_literal_end` | 11 | Review hotspot |
| `src/analyze.rs` | 289 | `find_parameter_open` | 10 | Review hotspot |
| `src/analyze.rs` | 117 | `parse_lint_names` | 8 | — |
| `src/analyze.rs` | 500 | `matching_delimiter` | 8 | — |
| `src/analyze.rs` | 395 | `simple_let_binding` | 7 | — |
| `src/lexer.rs` | 270 | `read_punctuation` | 7 | — |
| `src/lexer.rs` | 164 | `read_raw_string` | 6 | — |
| `src/lexer.rs` | 203 | `read_quoted_contents` | 6 | — |
| `src/lexer.rs` | 241 | `read_identifier` | 6 | — |
| `src/main.rs` | 15 | `run` | 6 | — |
| `src/analyze.rs` | 151 | `find_functions` | 5 | — |
| `src/lexer.rs` | 123 | `skip_block_comment` | 5 | — |
| `src/lexer.rs` | 143 | `raw_string_prefix` | 5 | — |
| `src/analyze.rs` | 382 | `simple_parameter_name` | 4 | — |
| `src/analyze.rs` | 446 | `inside_nested_function` | 4 | — |
| `src/lexer.rs` | 259 | `read_number` | 4 | — |
| `src/lib.rs` | 109 | `audit_project` | 4 | — |
| `src/analyze.rs` | 414 | `is_underscore_identifier` | 3 | — |
| `src/analyze.rs` | 420 | `make_binding` | 3 | — |
| `src/lexer.rs` | 117 | `skip_line_comment` | 3 | — |
| `src/lib.rs` | 138 | `physical_line_count` | 3 | — |
| `src/main.rs` | 42 | `utc_date_from_epoch_days` | 3 | — |
| `src/report.rs` | 233 | `write_report` | 3 | — |
| `src/analyze.rs` | 521 | `is_punctuation` | 2 | — |
| `src/discover.rs` | 7 | `discover_sources` | 2 | — |
| `src/lexer.rs` | 87 | `advance` | 2 | — |
| `src/lexer.rs` | 108 | `push_punctuation` | 2 | — |
| `src/lexer.rs` | 287 | `is_identifier_start` | 2 | — |
| `src/lexer.rs` | 291 | `is_identifier_continue` | 2 | — |
| `src/lexer.rs` | 342 | `tokenizer_handles_byte_raw_strings_escaped_chars_and_unicode_identifiers` | 2 | — |
| `src/lib.rs` | 81 | `fmt` | 2 | — |
| `src/main.rs` | 8 | `main` | 2 | — |
| `src/main.rs` | 35 | `utc_date` | 2 | — |
| `src/analyze.rs` | 25 | `analyze_source` | 1 | — |
| `src/analyze.rs` | 535 | `lint_attributes_report_allow_expect_and_cfg_attr` | 1 | — |
| `src/analyze.rs` | 562 | `underscore_bindings_distinguish_single_and_multiple_occurrences` | 1 | — |
| `src/analyze.rs` | 593 | `complexity_counts_control_flow_logical_operators_question_and_match_arms` | 1 | — |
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
| `src/lib.rs` | 102 | `source` | 1 | — |
| `src/lib.rs` | 152 | `physical_lines_count_newlines_and_final_unterminated_line` | 1 | — |
| `src/main.rs` | 67 | `utc_date_formats_epoch_day` | 1 | — |
| `src/main.rs` | 72 | `utc_date_handles_leap_day` | 1 | — |
| `src/report.rs` | 200 | `render_summary` | 1 | — |
| `src/report.rs` | 261 | `likely_unused_binding_count` | 1 | — |
| `src/report.rs` | 269 | `markdown_path` | 1 | — |
| `tests/cli.rs` | 11 | `new` | 1 | — |
| `tests/cli.rs` | 22 | `path` | 1 | — |
| `tests/cli.rs` | 26 | `run` | 1 | — |
| `tests/cli.rs` | 34 | `write_source` | 1 | — |
| `tests/cli.rs` | 46 | `drop` | 1 | — |
| `tests/cli.rs` | 52 | `cli_writes_a_dated_report_and_prints_project_totals` | 1 | — |
| `tests/cli.rs` | 104 | `cli_reports_lint_suppressions_and_underscore_binding_candidates` | 1 | — |
| `tests/cli.rs` | 156 | `audit_measures_utf8_bytes_and_physical_lines` | 1 | — |
| `tests/cli.rs` | 170 | `cli_ranks_function_complexity_and_flags_threshold_boundaries` | 1 | — |
| `tests/cli.rs` | 219 | `audit_discovers_sorted_rust_files_and_skips_build_and_git_directories` | 1 | — |
| `tests/cli.rs` | 238 | `cli_continues_after_an_invalid_utf8_source_file` | 1 | — |
| `tests/cli.rs` | 260 | `cli_returns_an_error_when_the_report_directory_cannot_be_created` | 1 | — |
| `tests/cli.rs` | 274 | `audit_returns_a_discovery_error_for_a_missing_root` | 1 | — |
| `tests/cli.rs` | 285 | `audit_does_not_follow_symlinked_files_or_directories` | 1 | — |
| `tests/cli.rs` | 306 | `cli_rejects_unexpected_arguments` | 1 | — |

> Complexity is a lexical estimate: start at 1 per function, add 1 for each `if`, loop, `&&`, `||`, and `?`, and add one for each `match` arm after the first. Macros are not expanded; decision-like tokens inside invocations may be counted lexically. Syntax edge cases can make these values differ from AST-based tools.

## Allowed or expected lint attributes

_No literal `allow` or `expect` lint attributes found._

## Underscore-prefixed binding candidates

| File | Line | Function | Binding | Occurrences | Assessment |
| --- | ---: | --- | --- | ---: | --- |
| `src/main.rs` | 17 | `run` | `_program` | 1 | Likely unused |

> Underscore-prefixed names are lexical candidates, not compiler diagnostics. A name seen once in its function is marked likely unused; shadowing, macros, and complex Rust patterns can affect the result.
