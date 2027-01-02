//! `anvil mcp`: the assistant's surface, MCP over stdio (ST-07; `.ctdd/stories/ST-07/`).

mod call;
mod server;
pub(crate) mod tools;

use crate::modules;

const USAGE: &str = "Usage: anvil mcp [--store PATH]\nServes MCP over standard input and output; ends at end of input.\n";

/// Runs the server on `args` (what follows `mcp`: `--store PATH` or `--help` only); the exit code.
pub fn run(args: &[&str]) -> u8 {
    // A tool may hand SIGTERM down ignored, and an ignored signal survives exec: reset it so the server dies on TERM.
    unsafe { libc::signal(libc::SIGTERM, libc::SIG_DFL) };
    let store = match args {
        [] => None,
        ["--help"] => {
            print!("{USAGE}");
            return 0;
        }
        ["--store", p] if !p.is_empty() => Some(*p),
        _ => {
            eprintln!("error: unknown_option: {USAGE}");
            return 2;
        }
    };
    let modules = modules::all();
    if let Err(e) = modules::catalog(&modules, |_| true) {
        eprintln!("error: catalog_invalid: {}", e.message);
        return 1;
    }
    let server = server::Server {
        modules: &modules,
        store_flag: store,
    };
    match server.serve(std::io::stdin().lock(), std::io::stdout().lock()) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: output_failed: {e}");
            3
        }
    }
}
