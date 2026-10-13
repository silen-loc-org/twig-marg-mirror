# Margaret

Margaret is a dependency-free Rust project audit CLI. Run it once from the root of the Rust project you want to review; it scans all eligible Rust files, prints a short summary, and writes a detailed Markdown report.

## Build and run

Build Margaret once:

```sh
cargo build --release --manifest-path /path/to/marg/Cargo.toml
```

From the root of the project to audit, run the built executable with no arguments:

```sh
/path/to/marg/target/release/marg
```

The executable is named `marg` and has no subcommands, flags, configuration files, network access, or third-party crate dependencies. Unexpected arguments are rejected with exit code 2. Fatal discovery or report-write errors exit nonzero; unreadable individual source files are listed as warnings and the remaining files are still analyzed.

## Report

Each run writes:

```text
docs/reports/report-marge-YYYY-MM-DD.md
```

The date is UTC. A second run on the same UTC day replaces that day's report. The report contains project totals; a complete Rust-file inventory; byte and physical-line counts; per-function estimated complexity; ranked large-file and complexity hotspots; allowed/expected lint attributes; underscore-prefixed binding candidates; scan warnings; thresholds; and analysis limitations.

## What is measured

- **Source files:** recursively discovered `.rs` files, in stable path order. Directories named `.git` and `target` are skipped, and symlinks are not followed.
- **File size:** UTF-8 bytes and physical lines (each LF-terminated line counts once; a nonempty final line without LF also counts). Files over 500 physical lines are marked for review.
- **Lint attributes:** literal `allow` and `expect` attributes are listed with their lint names and source lines, including nested occurrences inside `cfg_attr`. Conditional attributes are reported even when Margaret cannot determine whether their condition is active. This is not a calculation of Rust's effective lint levels and does not invoke Clippy.
- **Underscore-prefixed names:** straightforward `_name` function parameters and `let` bindings are listed. If the name occurs once within its function, it is marked **Likely unused**; more occurrences are marked **Referenced or ambiguous**. This occurrence heuristic can be affected by shadowing and does not cover all patterns or binding forms.
- **Function complexity:** the estimate starts at 1 per function body, adds 1 for each `if`, `for`, `while`, `loop`, `&&`, `||`, and `?`, and adds one for each `match` arm after the first. Scores of 10 or higher are marked for review. The report shows every detected function, not only hotspots.

## Limitations

Margaret uses a small standard-library-only lexical scanner, not `rustc`, Clippy, or a complete Rust parser. Comments and string/character literal contents are ignored, but syntax edge cases, macros, complex binding patterns, and shadowing can make findings incomplete or misleading. Macro invocations are not expanded, so decision-like tokens in their source text may be counted; closure branches are folded into the surrounding function estimate. Complexity values are estimates, not compiler diagnostics or a substitute for code review. Thresholds are fixed defaults, not project-specific policy.
