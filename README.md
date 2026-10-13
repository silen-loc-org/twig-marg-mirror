# Margaret

Margaret audits Rust projects for lint suppressions, potentially hidden unused bindings, oversized files, and estimated function complexity. Use the CLI for a one-shot report, or run its MCP server so a coding agent can repeat the audit while fixing findings.

## Build and run

Build Margaret:

```sh
cargo build --release --manifest-path /path/to/marg/Cargo.toml
```

Margaret requires Rust 1.88 or newer.

From the root of the Rust project to audit, run the executable with no arguments:

```sh
/path/to/marg/target/release/marg
```

This keeps the original CLI behavior: print a summary and write a detailed report. Fatal discovery or report-write errors exit nonzero; unreadable individual inputs appear as scan warnings.

## OpenCode MCP

Launch Margaret as a local MCP server over stdio:

```sh
/path/to/marg/target/release/marg mcp
```

Add it to OpenCode's `opencode.json` or `opencode.jsonc` configuration with a local server entry and set `cwd` to the project workspace. See [docs/opencode-mcp.md](docs/opencode-mcp.md) for a copyable configuration and agent workflow.

The `audit_project` tool reruns the audit each time it is called, returns machine-readable findings and complexity metrics, and writes the same dated Markdown report as the CLI. Lint suppressions and incomplete scans are explicitly marked in the result so the agent can fix the cause and rerun.

## Report

Each run writes:

```text
docs/reports/report-marge-YYYY-MM-DD.md
```

The date is UTC. A second run on the same UTC day replaces that day's report. The report contains project totals; a Rust-file inventory; byte and physical-line counts; per-function estimated complexity; ranked file/function measurements; hard-blocking lint suppressions; underscore-prefixed binding candidates; scan warnings; thresholds; and analysis limitations.

## What is measured

- **Source files:** recursively discovered `.rs` files, in stable path order. Directories named `.git` and `target` are skipped, and symlinks are not followed.
- **File size:** UTF-8 bytes and physical lines (each LF-terminated line counts once; a nonempty final line without LF also counts). Files over 500 physical lines are marked for review.
- **Lint suppressions:** Rust `allow` and `expect` attributes are hard blockers for every lint, including Clippy and non-Clippy lints. This covers crate/item attributes and conditional occurrences inside `cfg_attr`. Cargo `[lints]`/`[workspace.lints]` levels set to `allow`, Cargo build and target-specific rustflags/rustdocflags, and visible `RUSTFLAGS`, `RUSTDOCFLAGS`, or `CARGO_ENCODED_RUSTFLAGS` allow flags are also blockers.
- **Underscore-prefixed names:** straightforward `_name` function parameters and `let` bindings are listed. If the name occurs once within its function, it is marked **Likely unused**; more occurrences are marked **Referenced or ambiguous**. This occurrence heuristic can be affected by shadowing and does not cover all patterns or binding forms.
- **Function complexity:** the estimate starts at 1 per function body, adds 1 for each `if`, `for`, `while`, `loop`, `&&`, `||`, and `?`, and adds one for each `match` arm after the first. Scores of 10 or higher are highlighted for review, but are not a pass/fail condition. Use scores to identify genuinely oversized or branch-heavy functions; do not mechanically minimize them by splitting clear code into unnecessary helpers or indirections.

## Audit status

- **Clear:** no supported suppression was detected and all scanned inputs were readable and parseable.
- **Blocked:** one or more supported lint-suppression mechanisms were detected. Each finding identifies its source, mechanism, and lint where available.
- **Incomplete:** an input could not be read or parsed, or a Cargo config includes settings outside the scan, so absence of suppressions could not be verified. When blockers and scan warnings both exist, status is **Blocked** and `verification_complete` is false.

## Limitations

Margaret uses a lexical Rust scanner, not `rustc`, Clippy, or a complete Rust parser. Comments and string/character literal contents are ignored, but syntax edge cases, macros, complex binding patterns, and shadowing can make findings incomplete or misleading. Macro invocations are not expanded, so decision-like tokens in their source text may be counted; closure branches are folded into the surrounding function estimate.

The configuration scan checks manifests and Cargo config files inside the audited workspace plus `RUSTFLAGS`, `RUSTDOCFLAGS`, and `CARGO_ENCODED_RUSTFLAGS` visible to the Margaret process. Cargo config `include` files make the scan incomplete. It does not execute Clippy, build scripts, generated code, arbitrary compiler wrappers, parent-directory/global Cargo configuration, or CI-only compiler invocations. These dynamic/external mechanisms are not proven absent. Complexity values are estimates, not compiler diagnostics or a substitute for code review; fixed hotspot thresholds are review aids, not project-specific policy.
