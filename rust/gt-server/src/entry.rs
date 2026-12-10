//! Port of `src/index.ts` and `src/server/main.ts`: pick the CLI or the server, run it and return the exit code.

use std::io::IsTerminal;
use std::sync::Arc;
use std::time::Duration;

use gt_net::cache::disk_doc_cache;
use gt_net::config::config;
use gt_net::constants::{SERVER_NAME, SERVER_VERSION};
use gt_net::logger::{LogEntry, log};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::cli::args::{CliError, StdinFuture};
use crate::cli::commands::{Route, route};
use crate::cli::flush::prune_in_background;
use crate::cli::run::run_cli;
use crate::host::Host;
use crate::server_cli::handle_cli_flags;
use crate::stdio::{EOF_GRACE, serve};
use crate::version_check::{check_for_update, format_update_notice, set_pending_update};

const PRUNE_INTERVAL: Duration = Duration::from_secs(3600);

fn process_stdin() -> StdinFuture {
    Box::pin(async {
        if std::io::stdin().is_terminal() {
            return Err(CliError::Usage("'-' reads stdin, but stdin is a terminal".into()));
        }
        let mut bytes = Vec::new();
        tokio::io::stdin().read_to_end(&mut bytes).await.map_err(|e| CliError::Other(e.to_string()))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    })
}

async fn write_all(mut out: impl tokio::io::AsyncWrite + Unpin, text: &str) {
    let _ = out.write_all(text.as_bytes()).await;
    let _ = out.flush().await;
}

async fn cli(host: Arc<dyn Host>, args: Vec<String>) -> i32 {
    if let Err(message) = host.configure(true) {
        write_all(tokio::io::stderr(), &format!("gt-mcp: {message}\n")).await;
        return 2;
    }
    prune_in_background();
    let result = run_cli(host, &args, &process_stdin).await;
    write_all(tokio::io::stderr(), &result.err).await;
    write_all(tokio::io::stdout(), &result.out).await;
    result.code
}

/// Removes expired entries and caps the disk cache at 1000 files, once now and then hourly: a long-lived stdio
/// session can pass the cap many times over, and a boot-only prune never brings it back down.
fn start_pruning() {
    tokio::spawn(async {
        let mut tick = tokio::time::interval(PRUNE_INTERVAL);
        loop {
            tick.tick().await;
            disk_doc_cache().prune(1000).await;
        }
    });
}

/// GT_NO_UPDATE_CHECK=1 means no registry request at all, not just no notice.
fn start_update_check() {
    if config().no_update_check {
        return;
    }
    tokio::spawn(async {
        if let Some(latest) = check_for_update().await {
            set_pending_update(&latest);
            log(LogEntry::warn(&format_update_notice(&latest)));
        }
    });
}

/// Windows delivers only Ctrl+C (Node's SIGINT there).
#[cfg(not(unix))]
async fn shutdown_signal() {
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}

#[cfg(unix)]
async fn shutdown_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    let (Ok(mut term), Ok(mut int)) = (signal(SignalKind::terminate()), signal(SignalKind::interrupt())) else {
        return std::future::pending().await;
    };
    tokio::select! { _ = term.recv() => {}, _ = int.recv() => {} }
}

async fn stdio(host: Arc<dyn Host>) -> i32 {
    log(LogEntry::info(&format!("{SERVER_NAME} v{SERVER_VERSION} running via stdio [{}]", host.install_id())));
    start_pruning();
    start_update_check();
    let mut out = tokio::io::stdout();
    let serving = serve(host, tokio::io::stdin(), &mut out, &|entry| log(entry), EOF_GRACE);
    tokio::select! { () = serving => {}, () = shutdown_signal() => {} }
    0
}

async fn server(host: Arc<dyn Host>, args: Vec<String>) -> i32 {
    if let Err(message) = host.configure(false) {
        write_all(tokio::io::stderr(), &format!("Error: {message}\n")).await;
        return 1;
    }
    if let Some(text) = handle_cli_flags(host.as_ref(), &args) {
        write_all(tokio::io::stdout(), &text).await;
        return 0;
    }
    match config().http_port.clone().filter(|p| !p.is_empty()) {
        Some(port) => {
            start_pruning();
            start_update_check();
            crate::http::run(host, &port, shutdown_signal()).await
        }
        None => stdio(host).await,
    }
}

/// The whole program: `args` are the command-line arguments after the program name. The caller exits with the result.
pub async fn run(host: Arc<dyn Host>, args: Vec<String>) -> i32 {
    match route(&args, std::io::stdin().is_terminal()) {
        Route::Cli => cli(host, args).await,
        Route::Server => server(host, args).await,
    }
}
