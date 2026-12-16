//! phaedrus — MCP server for the research feed (stdio).
//!
//! Serves the estate's literature watch: the curated findings store
//! and the watchlist, plus the one-way revenue seam into lupin
//! (draft-only; lupin owns its ledger). Named by the Owner (2026-10-19)
//! for Pirsig's Phaedrus — the pursuit of Quality before adoption.
//!
//! As of 0.2.0 (WS2 of the MCP standardization program, decision
//! D-113) this server runs on rmcp, the official Rust MCP SDK, and
//! speaks the modern protocol era only (2026-07-28): sessions open
//! with `server/discover`, and every request carries its protocol
//! version in `_meta` — there is no `initialize` handshake. Legacy
//! contact is refused at the stdio front door (see `guard`) with
//! the typed `-32022` unsupported-version error, naming 2026-07-28
//! as the one supported version. The findings/watchlist markdown
//! files and the on-disk inbox format are unchanged.
//!
//! 0.3.0 adds the P-1 research-query path: `research_submit`
//! accepts `kind: "query"` (with an optional caller `ref`) and
//! returns the filed query's candidate id, and `query_status`
//! correlates an id or ref with its curated answer. Curation
//! stays human; the server only makes the linkage addressable.
//!
//! Usage: `phaedrus [--config <path>] [--root <dir>]
//! [--lupin-root <dir>]`. The roots resolve flag >
//! `$RESEARCH_ROOT` / `$LUPIN_ROOT` > the XDG config file's
//! `root` / `lupin_root` (see `config`), then
//! `$HOME/workspace/research-feed-20261019` and
//! `$HOME/workspace/revenue-alignment-20261019`.

#![forbid(unsafe_code)]

mod config;
mod guard;
mod server;
mod store;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use config::FileConfig;
use rmcp::ServiceExt;
use rmcp::transport::async_rw::AsyncRwTransport;
use server::Config;
use tokio::sync::Mutex;

/// The resolved launch configuration: the store roots plus the
/// transport/runtime settings the config file also carries.
struct Launch {
    cfg: Config,
    duplex_buffer_bytes: usize,
    worker_threads: usize,
}

/// Extract the `--config <path>` flag (and its `--config=<path>`
/// form) from the argument list, removing it. A flag with no
/// value is a startup error, not a silent default.
fn take_config_flag(args: &mut Vec<String>) -> Result<Option<PathBuf>, String> {
    let mut found: Option<PathBuf> = None;
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--config" {
            if index + 1 >= args.len() {
                return Err("--config requires a value".to_string());
            }
            found = Some(PathBuf::from(args[index + 1].clone()));
            args.drain(index..=index + 1);
        } else if let Some(value) = args[index].strip_prefix("--config=") {
            found = Some(PathBuf::from(value.to_string()));
            args.remove(index);
        } else {
            index += 1;
        }
    }
    Ok(found)
}

/// Parse the baseline's CLI over the config file: `--root`,
/// `--lupin-root`, the `RESEARCH_ROOT` / `LUPIN_ROOT`
/// fallbacks, the file's `root` / `lupin_root`, then the
/// compiled-in home defaults; unknown args warned about and
/// ignored (the baseline's behavior).
fn parse_config(args: &[String], file: &FileConfig) -> Launch {
    let mut root: Option<PathBuf> = std::env::var_os("RESEARCH_ROOT")
        .map(PathBuf::from)
        .or_else(|| file.root.clone());
    let mut lupin_root: Option<PathBuf> = std::env::var_os("LUPIN_ROOT")
        .map(PathBuf::from)
        .or_else(|| file.lupin_root.clone());
    let mut argv = args.iter();
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--root" => root = argv.next().map(PathBuf::from),
            "--lupin-root" => lupin_root = argv.next().map(PathBuf::from),
            other => eprintln!("phaedrus: ignoring unknown arg {other}"),
        }
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let root = root.unwrap_or_else(|| home.join("workspace").join("research-feed-20261019"));
    let lupin_root =
        lupin_root.unwrap_or_else(|| home.join("workspace").join("revenue-alignment-20261019"));
    Launch {
        cfg: Config { root, lupin_root },
        duplex_buffer_bytes: file.duplex_buffer_bytes,
        worker_threads: file.worker_threads,
    }
}

/// Wire the pieces together: the guard owns stdio, the SDK service
/// sits behind an in-process duplex, and a pump copies its responses
/// back to stdout through the same lock the guard writes with.
async fn run(cfg: Config, duplex_buffer_bytes: usize) -> std::io::Result<()> {
    let (client_side, server_side) = tokio::io::duplex(duplex_buffer_bytes);
    let (server_read, server_write) = tokio::io::split(server_side);
    let (client_read, client_write) = tokio::io::split(client_side);
    let stdout: guard::SharedStdout = Arc::new(Mutex::new(tokio::io::stdout()));

    let ordering = guard::Ordering::new();
    let handler = server::PhaedrusServer::new(cfg);
    let serve = tokio::spawn(async move {
        let transport = AsyncRwTransport::new_server(server_read, server_write);
        match handler.serve(transport).await {
            Ok(running) => running
                .waiting()
                .await
                .map(|_| ())
                .map_err(|e| std::io::Error::other(e.to_string())),
            // The client closed the connection before selecting a
            // lifecycle (a probe, a spawn check, a client that only
            // ever wanted the refusal): the baseline treated bare
            // EOF as a clean end of session, and so do we.
            Err(rmcp::service::ServerInitializeError::ConnectionClosed(_)) => Ok(()),
            Err(e) => Err(std::io::Error::other(e.to_string())),
        }
    });
    let mut pump = tokio::spawn(guard::pump(
        client_read,
        Arc::clone(&stdout),
        Arc::clone(&ordering),
    ));

    // When stdin reaches EOF the guard shuts the duplex write side
    // down, which ends the SDK service; the pump ends when the
    // service's transport drops. The pump wait is bounded as a
    // backstop: a response still in flight when the service ends
    // gets its chance to drain, but a wedged pump cannot hang exit.
    let guard_result = guard::run(tokio::io::stdin(), client_write, stdout, ordering).await;
    let serve_result = match serve.await {
        Ok(result) => result,
        Err(e) => Err(std::io::Error::other(e.to_string())),
    };
    if tokio::time::timeout(std::time::Duration::from_secs(2), &mut pump)
        .await
        .is_err()
    {
        pump.abort();
    }
    guard_result.and(serve_result)
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let config_path = match take_config_flag(&mut args) {
        Ok(Some(path)) => path,
        Ok(None) => config::default_config_path(),
        Err(e) => {
            eprintln!("phaedrus: {e}");
            return ExitCode::FAILURE;
        }
    };
    let file = match FileConfig::load(&config_path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("phaedrus: {e}");
            return ExitCode::FAILURE;
        }
    };
    let launch = parse_config(&args, &file);
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(launch.worker_threads)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("phaedrus: cannot start runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(launch.cfg, launch.duplex_buffer_bytes)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("phaedrus: serve loop ended: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_config_accepts_forms() {
        let file = FileConfig::default();
        let launch = parse_config(&[], &file);
        assert!(launch.cfg.root.ends_with("research-feed-20261019"));
        assert!(launch.cfg.lupin_root.ends_with("revenue-alignment-20261019"));
        assert_eq!(launch.duplex_buffer_bytes, config::DEFAULT_DUPLEX_BUFFER_BYTES);
        assert_eq!(launch.worker_threads, config::DEFAULT_WORKER_THREADS);
        let launch = parse_config(
            &[
                "--root".to_string(),
                "/tmp/feed".to_string(),
                "--lupin-root".to_string(),
                "/tmp/lupin".to_string(),
            ],
            &file,
        );
        assert_eq!(launch.cfg.root, PathBuf::from("/tmp/feed"));
        assert_eq!(launch.cfg.lupin_root, PathBuf::from("/tmp/lupin"));
    }

    #[test]
    fn parse_config_file_layer_below_flags() {
        let file = FileConfig {
            root: Some(PathBuf::from("/file/feed")),
            lupin_root: Some(PathBuf::from("/file/lupin")),
            duplex_buffer_bytes: 4096,
            worker_threads: 3,
        };
        let launch = parse_config(&[], &file);
        assert_eq!(launch.cfg.root, PathBuf::from("/file/feed"));
        assert_eq!(launch.cfg.lupin_root, PathBuf::from("/file/lupin"));
        assert_eq!(launch.duplex_buffer_bytes, 4096);
        assert_eq!(launch.worker_threads, 3);
        let launch = parse_config(&["--root".to_string(), "/tmp/feed".to_string()], &file);
        assert_eq!(launch.cfg.root, PathBuf::from("/tmp/feed"));
        assert_eq!(launch.cfg.lupin_root, PathBuf::from("/file/lupin"));
    }
}
