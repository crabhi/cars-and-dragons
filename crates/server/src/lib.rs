//! The standalone shell: a local SQLite file, content from disk, loopback HTTP.

mod sqlite;

pub use sqlite::Sqlite;

use axum::Router;
use axum::extract::{Form, Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use dm_core::store::{self, GUIDE, Page, STORIES};
use dm_core::{Ctx, Error, Options, Result, admin, content, mcp};
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};

/// The only user of a standalone server.
const OWNER: &str = "local";

pub fn now() -> String {
    let now = time::OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .unwrap_or(time::OffsetDateTime::UNIX_EPOCH);
    now.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

pub fn context(db: &Sqlite, options: Options) -> Ctx<'_, Sqlite> {
    Ctx {
        db,
        owner: OWNER.into(),
        now: now(),
        options,
    }
}

/// Read every page under `guide` and `stories` in the content directory.
pub fn read_content(dir: &std::path::Path) -> Result<Vec<Page>> {
    let io = |e: std::io::Error| Error(format!("reading {}: {e}", dir.display()));
    let mut pages = vec![];
    for scope in [GUIDE, STORIES] {
        let root = dir.join(scope);
        let mut files = vec![];
        let mut folders = vec![root.clone()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).map_err(io)? {
                let path = entry.map_err(io)?.path();
                if path.is_dir() {
                    folders.push(path)
                } else {
                    files.push(path)
                }
            }
        }
        // Monsters get the plain ID when names clash, and glossary entries come last.
        let rank = |p: &std::path::Path| {
            let order = [
                "monsters",
                "spells",
                "weapons",
                "magic-items",
                "rules",
                "classes",
                "origins",
                "glossary",
            ];
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let json = p.extension().is_some_and(|e| e == "json");
            (json, order.iter().position(|o| json && *o == stem), p.to_path_buf())
        };
        files.sort_by_key(|p| rank(p));
        for path in files {
            let text = || std::fs::read_to_string(&path).map_err(io);
            match path.extension().and_then(|e| e.to_str()) {
                Some("json") => pages.extend(content::json_pages(scope, &text()?)?),
                Some("md") => {
                    let name = path.strip_prefix(&root).unwrap_or(&path).with_extension("");
                    // A story's own page is named after its folder.
                    let name = name.to_string_lossy().replace('\\', "/");
                    let name = name.strip_suffix("/index").unwrap_or(&name);
                    pages.push(content::markdown(scope, name, &text()?)?);
                }
                _ => {}
            }
        }
    }
    content::unique(&mut pages);
    Ok(pages)
}

enum Ask {
    Mcp(Value),
    Admin {
        path: String,
        query: HashMap<String, String>,
        form: Option<HashMap<String, String>>,
    },
}

enum Answer {
    Mcp(Option<Value>),
    Admin(admin::Response),
}

type Job = (Ask, oneshot::Sender<Answer>);

/// Run one request at a time, so each tool call sees the finished work of the last.
async fn work(db: Rc<Sqlite>, options: Options, mut jobs: mpsc::Receiver<Job>) {
    while let Some((ask, reply)) = jobs.recv().await {
        let ctx = context(&db, options);
        let answer = match ask {
            Ask::Mcp(message) => Answer::Mcp(mcp::handle(&ctx, &message).await),
            Ask::Admin { path, query, form } => Answer::Admin(admin::handle(&ctx, &path, &query, form.as_ref()).await),
        };
        // The client may have gone away.
        let _ = reply.send(answer);
    }
}

#[derive(Clone)]
struct App(mpsc::Sender<Job>);

impl App {
    async fn ask(&self, ask: Ask) -> Option<Answer> {
        let (tx, rx) = oneshot::channel();
        self.0.send((ask, tx)).await.ok()?;
        rx.await.ok()
    }
}

/// Web pages on other sites must not be able to reach the local server, neither
/// directly nor by pointing their own domain name at this computer.
fn local(headers: &HeaderMap) -> bool {
    let is_local = |host: &str| {
        let host = host
            .rsplit_once(':')
            .map_or(host, |(h, port)| if port.ends_with(']') { host } else { h });
        matches!(host, "localhost" | "127.0.0.1" | "[::1]")
    };
    let text = |name| headers.get(name).map(|v| v.to_str().unwrap_or("?"));
    text(header::HOST).is_some_and(is_local)
        && text(header::ORIGIN).is_none_or(|o| o.strip_prefix("http://").is_some_and(is_local))
}

async fn mcp_post(State(app): State<App>, headers: HeaderMap, body: String) -> Response {
    if !local(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(message) = serde_json::from_str(&body) else {
        return (StatusCode::BAD_REQUEST, "the body is not JSON").into_response();
    };
    match app.ask(Ask::Mcp(message)).await {
        Some(Answer::Mcp(Some(reply))) => axum::Json(reply).into_response(),
        Some(_) => StatusCode::ACCEPTED.into_response(),
        None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn admin_page(app: App, headers: HeaderMap, ask: Ask) -> Response {
    if !local(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match app.ask(ask).await {
        Some(Answer::Admin(r)) => {
            let status = StatusCode::from_u16(r.status).unwrap_or(StatusCode::OK);
            let policy = "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'";
            (
                status,
                [
                    (header::CONTENT_TYPE, r.kind),
                    (header::CONTENT_SECURITY_POLICY, policy),
                ],
                r.body,
            )
                .into_response()
        }
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// The HTTP routes. Must be called inside a `LocalSet`, where the database lives.
pub fn router(db: Sqlite, options: Options) -> Router {
    let (tx, rx) = mpsc::channel(64);
    tokio::task::spawn_local(work(Rc::new(db), options, rx));
    let home = |State(app): State<App>, headers: HeaderMap| {
        admin_page(
            app,
            headers,
            Ask::Admin {
                path: String::new(),
                query: HashMap::new(),
                form: None,
            },
        )
    };
    let read = |State(app): State<App>, Path(path): Path<String>, Query(query), headers: HeaderMap| {
        admin_page(
            app,
            headers,
            Ask::Admin {
                path,
                query,
                form: None,
            },
        )
    };
    let write = |State(app): State<App>, Path(path): Path<String>, headers: HeaderMap, Form(form)| {
        admin_page(
            app,
            headers,
            Ask::Admin {
                path,
                query: HashMap::new(),
                form: Some(form),
            },
        )
    };
    Router::new()
        .route("/mcp", post(mcp_post))
        .route("/", get(home))
        .route("/{*path}", get(read).post(write))
        .with_state(App(tx))
}

pub async fn prepare(db: &Sqlite, pages: &[Page]) -> Result<usize> {
    store::migrate(db).await?;
    store::import(&context(db, Options::default()), pages).await
}

pub async fn serve(db: Sqlite, options: Options, listener: tokio::net::TcpListener) -> std::io::Result<()> {
    let app = Arc::new(router(db, options));
    axum::serve(listener, Arc::unwrap_or_clone(app)).await
}
