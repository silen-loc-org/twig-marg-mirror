use std::env;
use std::process;

use margaret::audit_project;
use margaret::report::{render_summary, write_report};

fn main() {
    if let Err((exit_code, message)) = run() {
        eprintln!("marg: {message}");
        process::exit(exit_code);
    }
}

fn run() -> Result<(), (i32, String)> {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, None) => run_cli(),
        (Some(command), None) if command == "mcp" => {
            margaret::mcp::serve_stdio().map_err(|error| (1, error))
        }
        _ => Err((
            2,
            "this command takes no arguments; run it from the project root (or use `marg mcp` to start the MCP server)".to_owned(),
        )),
    }
}

fn run_cli() -> Result<(), (i32, String)> {
    let root = env::current_dir().map_err(|error| (1, error.to_string()))?;
    let date = margaret::utc_date().map_err(|error| (1, error))?;
    let report = audit_project(&root).map_err(|error| (1, error.to_string()))?;
    let report_path =
        write_report(&root, &date, &report).map_err(|error| (1, error.to_string()))?;

    println!("{}", render_summary(&report, &report_path));
    Ok(())
}
