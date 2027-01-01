//! The standalone shell: a local SQLite file, content from disk, loopback HTTP.

mod jev;
mod sqlite;

pub use jev::Jev;
pub use sqlite::Sqlite;

use axum::Router;
use axum::extract::{Form, Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use dm_core::store::{self, GUIDE, Page, STORIES};
use dm_core::users::{self, Role, User};
use dm_core::{Ctx, Db, Error, Result, admin, content, mcp, stmt};
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};

/// The standalone server has no login and only answers its own computer, so whoever asks is this user.
pub const DEV_USER: &str = "dev@localhost";

pub fn now() -> String {
    let now = time::OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .unwrap_or(time::OffsetDateTime::UNIX_EPOCH);
    now.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

/// A request of someone with this role.
pub fn context<'a>(db: &'a Sqlite, email: &str, role: Role) -> Ctx<'a, Sqlite> {
    Ctx {
        db,
        user: User {
            email: email.into(),
            role,
        },
        logout: None,
        now: now(),
    }
}

/// Read every page under `guide` and `stories` in the content directory.
pub fn read_content(dir: &std::path::Path) -> Result<Vec<Page>> {
    let io = |e: std::io::Error| Error(format!("reading {}: {e}", dir.display()));
    let mut pages = vec![];
    let mut seen = std::collections::HashSet::new();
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
        for path in files.iter().filter(|p| p.extension().is_some_and(|e| e == "md")) {
            let name = path.strip_prefix(&root).unwrap_or(path).with_extension("");
            let name = name.to_string_lossy().replace('\\', "/");
            // A story's own page is named after its folder, and rules after the file alone.
            let name = name.strip_suffix("/index").unwrap_or(&name);
            let name = if name.starts_with("srd/") {
                name.rsplit('/').next().unwrap_or(name)
            } else {
                name
            };
            let page = content::markdown(scope, name, &std::fs::read_to_string(path).map_err(io)?)?;
            if !seen.insert(page.reference()) {
                return Err(format!("two files make the page {}", page.reference()).into());
            }
            pages.push(page);
        }
    }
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
    /// The user is not in the table.
    Stranger,
}

type Job = (Ask, oneshot::Sender<Answer>);

/// Run one request at a time, so each tool call sees the finished work of the last.
async fn work(db: Rc<Sqlite>, mut jobs: mpsc::Receiver<Job>) {
    while let Some((ask, reply)) = jobs.recv().await {
        // The same question that a real login leads to.
        let Ok(Some(user)) = users::find(&*db, DEV_USER).await else {
            let _ = reply.send(Answer::Stranger);
            continue;
        };
        let ctx = context(&db, &user.email, user.role);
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
        Some(Answer::Stranger) => StatusCode::FORBIDDEN.into_response(),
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
            let headers = [
                (header::CONTENT_TYPE, r.kind),
                (header::CONTENT_SECURITY_POLICY, admin::POLICY),
            ];
            let go = r.location.map(|to| [(header::LOCATION, to)]);
            (status, headers, go, r.body).into_response()
        }
        Some(Answer::Stranger) => StatusCode::FORBIDDEN.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// The HTTP routes. Must be called inside a `LocalSet`, where the database lives.
pub fn router(db: Sqlite) -> Router {
    let (tx, rx) = mpsc::channel(64);
    tokio::task::spawn_local(work(Rc::new(db), rx));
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
    let now = now();
    db.batch(vec![
        stmt(
            "INSERT OR IGNORE INTO users (email, role, added) VALUES (?, 'admin', ?)",
            vec![DEV_USER.into(), now.into()],
        ),
        // Campaigns from before there were users.
        stmt(
            "UPDATE campaigns SET owner = ? WHERE owner = 'local'",
            vec![DEV_USER.into()],
        ),
    ])
    .await?;
    // No person does this, so the log names nobody.
    store::import(&context(db, "", Role::Admin), pages).await
}

pub async fn serve(db: Sqlite, listener: tokio::net::TcpListener) -> std::io::Result<()> {
    let app = Arc::new(router(db));
    axum::serve(listener, Arc::unwrap_or_clone(app)).await
}
