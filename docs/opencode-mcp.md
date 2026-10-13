# Add Margaret to OpenCode

Margaret's local MCP server lets OpenCode run the same audit repeatedly while an agent addresses findings. The server uses stdio and audits the working directory OpenCode gives it.

## 1. Build Margaret

From the Margaret repository:

```sh
cargo build --release
```

Building Margaret requires Rust 1.88 or newer.

Use the resulting executable at `target/release/marg`. OpenCode should be given an absolute executable path unless `marg` is installed somewhere on its `PATH`.

## 2. Configure the local MCP server

Add this entry to the OpenCode configuration for your project (`opencode.json` or `opencode.jsonc`):

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "marg": {
        "type": "local",
        "command": [
          "/absolute/path/to/marg/target/release/marg",
          "mcp"
        ],
        "cwd": "."
      }
    }
  }
}
```

Replace `/absolute/path/to/marg` with the directory containing the Margaret checkout. The `cwd` value is relative to the OpenCode workspace, so `"."` makes the audit target the project OpenCode has opened. If `marg` is on OpenCode's `PATH`, the command can instead be `["marg", "mcp"]`.

OpenCode also accepts this `mcp.servers.marg` entry in the user-level config if you want Margaret available in multiple workspaces. Keep the workspace-relative `cwd` so each session audits its currently opened project. V2 connects configured servers automatically; omit `disabled` or set it to `false`.

You can also let OpenCode write the project config from the workspace:

```sh
opencode mcp add marg -- /absolute/path/to/marg/target/release/marg mcp
```

Add `--global` if you want the server in the global OpenCode configuration instead of only this project.

## 3. Verify the connection

Start or reload OpenCode after changing the configuration. From the workspace, list configured MCP servers:

```sh
opencode mcp list
```

OpenCode normalizes the direct tool name to `marg_audit_project`; with its default Code Mode, the server is grouped under `tools.marg.audit_project`. You can prompt:

> Run Margaret's audit. Fix every hard-blocking lint suppression without adding or retaining suppressions. Address the other findings, then rerun the audit. Use complexity estimates to identify functions that are genuinely too large or branch-heavy; keep the implementation clear and direct instead of splitting functions into unnecessary helpers just to lower a score.

## Result and iteration behavior

The `audit_project` tool has no arguments: it audits the server's current working directory. Each call reads the current source and configuration again and rewrites the day's report at:

```text
docs/reports/report-marge-YYYY-MM-DD.md
```

The structured result includes all findings, per-function complexity scores, total/average/maximum complexity, the Markdown report, and one of these statuses:

- **`blocked`** — at least one supported suppression is present. All Rust `allow`/`expect` attributes, Cargo lint levels set to `allow`, and supported Rust allow compiler flags are blockers, including Clippy and non-Clippy lints. The agent must fix the underlying issue rather than silence it.
- **`incomplete`** — an input could not be read or parsed, or a Cargo config includes unscanned settings, so the audit cannot claim suppression checks are clear.
- **`clear`** — no supported suppression was found and scanned inputs were complete.

Complexity values are maintainability signals, not pass/fail criteria or numbers to minimize mechanically. The aim is to simplify genuinely oversized/tangled functions without creating unnecessary helper layers or indirections.

## Troubleshooting and scope

- If OpenCode cannot start Margaret, verify the executable path and ensure `mcp` is the second command argument.
- If the audit finds no Rust files, check that `cwd` points at the Rust workspace root. `.git` and `target` directories are intentionally excluded.
- If the result is `incomplete`, inspect `scan_warnings` for the unreadable or malformed file and rerun after fixing it.
- The scanner checks workspace `Cargo.toml` manifests, workspace `.cargo/config`/`.cargo/config.toml` (including target-specific rustflags), and `RUSTFLAGS`, `RUSTDOCFLAGS`, and `CARGO_ENCODED_RUSTFLAGS` visible to the server. Cargo config `include` files make the result incomplete. It does not execute Clippy or arbitrary builds and cannot prove the absence of suppression introduced by generated code, build scripts, parent/global Cargo config, compiler wrappers, or CI-only flags. The MCP result reports this limitation; do not treat an incomplete scan as clear.

OpenCode V2 local MCP configuration (`mcp.servers`, `type`, `command`, `cwd`, and `disabled`) is documented at <https://opencode.ai/v2/docs/mcp-servers>.
