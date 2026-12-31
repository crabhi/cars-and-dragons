use dm_core::store;
use dm_server::{Jev, Sqlite, prepare, read_content, serve};
use std::path::PathBuf;

const HELP: &str = "\
Usage: dm-server [--port 8484] [--db data/dm.db] [--content content] [--check] [--sql]

Serves MCP at http://127.0.0.1:PORT/mcp and debug pages at http://127.0.0.1:PORT/.
  --check      read and check the content, then exit
  --sql        print the content as SQL that fills an empty database, then exit

With a key for the decision model Jev in TYPESAFE_API_KEY, saved pages are checked for contradictions.";

struct Settings {
    port: u16,
    db: String,
    content: PathBuf,
    check: bool,
    sql: bool,
}

fn settings() -> Result<Settings, String> {
    let mut s = Settings {
        port: 8484,
        db: "data/dm.db".into(),
        content: "content".into(),
        check: false,
        sql: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--port" => s.port = value()?.parse().map_err(|_| "--port must be a number")?,
            "--db" => s.db = value()?,
            "--content" => s.content = value()?.into(),
            "--check" => s.check = true,
            "--sql" => s.sql = true,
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
    if s.sql {
        print!("{}", store::first_load(&pages));
        return Ok(());
    }
    if let Some(folder) = std::path::Path::new(&s.db).parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let db = Sqlite::open(&s.db).map_err(|e| e.0)?.with_jev(Jev::from_env());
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
        serve(db, listener).await.map_err(|e| e.to_string())
    })
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
