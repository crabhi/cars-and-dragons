use dm_core::Options;
use dm_server::{Sqlite, prepare, read_content, serve};
use std::path::PathBuf;

const HELP: &str = "\
Usage: dm-server [--port 8484] [--db data/dm.db] [--content content] [--rationale] [--check]

Serves MCP at http://127.0.0.1:PORT/mcp and debug pages at http://127.0.0.1:PORT/.
  --rationale  offer a \"why\" argument on every tool, for playtests
  --check      read and check the content, then exit";

struct Settings {
    port: u16,
    db: String,
    content: PathBuf,
    options: Options,
    check: bool,
}

fn settings() -> Result<Settings, String> {
    let mut s = Settings {
        port: 8484,
        db: "data/dm.db".into(),
        content: "content".into(),
        options: Options::default(),
        check: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--port" => s.port = value()?.parse().map_err(|_| "--port must be a number")?,
            "--db" => s.db = value()?,
            "--content" => s.content = value()?.into(),
            "--rationale" => s.options.rationale = true,
            "--check" => s.check = true,
            _ => return Err(HELP.into()),
        }
    }
    Ok(s)
}

fn run() -> Result<(), String> {
    let s = settings()?;
    let pages = read_content(&s.content).map_err(|e| e.0)?;
    if s.check {
        println!("{} pages are fine", pages.len());
        return Ok(());
    }
    if let Some(folder) = std::path::Path::new(&s.db).parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let db = Sqlite::open(&s.db).map_err(|e| e.0)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    tokio::task::LocalSet::new().block_on(&runtime, async {
        let changed = prepare(&db, &pages).await.map_err(|e| e.0)?;
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", s.port))
            .await
            .map_err(|e| format!("port {}: {e}", s.port))?;
        let at = listener.local_addr().map_err(|e| e.to_string())?;
        println!("{} pages, {changed} changed since last time", pages.len());
        println!("MCP at http://{at}/mcp, debug pages at http://{at}/");
        serve(db, s.options, listener).await.map_err(|e| e.to_string())
    })
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
