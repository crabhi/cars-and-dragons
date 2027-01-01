//! The Cloudflare shell: the same core over D1, for people who logged in through Cloudflare Access.

use dm_core::{Ctx, Error, Result, Row, Stmt, admin, mcp, users};
use futures_util::future::{Either, select};
use serde_json::Value;
use std::collections::HashMap;
use std::pin::pin;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use worker::{
    AbortController, D1Database, D1PreparedStatement, Date, Delay, Env, Fetch, Headers, Method, Request, RequestInit,
    Response, Url, event,
};

struct D1 {
    db: D1Database,
    /// The key of the decision model Jev, if the secret is set.
    jev: Option<String>,
}

/// Cloudflare Access serves this address on every domain that it protects.
const LOGOUT: &str = "/cdn-cgi/access/logout";

/// A page is saved before it is checked, so a slow answer is not worth waiting for.
const PATIENCE: Duration = Duration::from_secs(2);

async fn jev(key: &str, question: &Value) -> worker::Result<Value> {
    let headers = Headers::new();
    headers.set("Authorization", &format!("Bearer {key}"))?;
    headers.set("Content-Type", "application/json")?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(question.to_string().into()));
    let request = Request::new_with_init("https://api.typesafe.ai/v1/systemone", &init)?;
    let stop = AbortController::default();
    let signal = stop.signal();
    let answer = async {
        let mut response = Fetch::Request(request).send_with_signal(&signal).await?;
        match response.status_code() {
            200 => response.json().await,
            status => Err(worker::Error::RustError(format!("http status: {status}"))),
        }
    };
    match select(pin!(answer), pin!(Delay::from(PATIENCE))).await {
        Either::Left((answer, _)) => answer,
        Either::Right(_) => {
            stop.abort();
            Err(worker::Error::RustError("timeout".into()))
        }
    }
}

fn err(e: worker::Error) -> Error {
    Error(format!("database: {e}"))
}

impl D1 {
    fn prepare(&self, s: &Stmt) -> Result<D1PreparedStatement> {
        let params: Vec<JsValue> = s
            .params
            .iter()
            .map(|v| match v {
                Value::Null => JsValue::NULL,
                Value::Bool(b) => f64::from(u8::from(*b)).into(),
                Value::Number(n) => n.as_f64().unwrap_or(0.0).into(),
                Value::String(s) => s.as_str().into(),
                other => other.to_string().into(),
            })
            .collect();
        self.db.prepare(&s.sql).bind(&params).map_err(err)
    }
}

impl dm_core::Db for D1 {
    async fn query(&self, s: Stmt) -> Result<Vec<Row>> {
        self.prepare(&s)?.all().await.and_then(|r| r.results()).map_err(err)
    }

    async fn batch(&self, stmts: Vec<Stmt>) -> Result<()> {
        let all = stmts.iter().map(|s| self.prepare(s)).collect::<Result<Vec<_>>>()?;
        self.db.batch(all).await.map(|_| ()).map_err(err)
    }

    fn has_jev(&self) -> bool {
        self.jev.is_some()
    }

    async fn ask_jev(&self, question: &Value) -> Option<Result<Value>> {
        let answer = jev(self.jev.as_ref()?, question).await;
        Some(answer.map_err(|e| Error(format!("Jev did not answer: {e}"))))
    }

    fn clock(&self) -> f64 {
        Date::now().as_millis() as f64
    }
}

#[wasm_bindgen]
extern "C" {
    /// What Cloudflare knows about a login, as `access` of the context. The worker crate does not have it yet.
    type Access;

    #[wasm_bindgen(method, catch, js_name = getIdentity)]
    async fn get_identity(this: &Access) -> std::result::Result<JsValue, JsValue>;
}

/// The address that someone logged in with. Cloudflare sets `access` itself, and only after a login,
/// so nothing that a request contains can forge it.
async fn email(context: &worker::Context) -> Option<String> {
    let access = js_sys::Reflect::get(context.as_ref(), &"access".into()).ok()?;
    if !access.is_object() {
        return None;
    }
    let identity = access.unchecked_into::<Access>().get_identity().await.ok()?;
    js_sys::Reflect::get(&identity, &"email".into()).ok()?.as_string()
}

/// A browser sends the login with every request, also with those that other websites make it send.
/// It names the website in a form, and cannot send JSON to another one without asking first.
fn from_elsewhere(request: &Request, url: &Url) -> worker::Result<bool> {
    if request.method() != Method::Post {
        return Ok(false);
    }
    let header = |name| Ok::<_, worker::Error>(request.headers().get(name)?.unwrap_or_default());
    Ok(if url.path() == "/mcp" {
        !header("Content-Type")?.starts_with("application/json")
    } else {
        header("Origin")? != url.origin().ascii_serialization()
    })
}

/// Like the standalone server: RFC 3339 in UTC, without parts of a second.
fn now() -> String {
    let text = String::from(js_sys::Date::new_0().to_iso_string());
    format!("{}Z", text.split('.').next().unwrap_or_default())
}

fn pairs(text: &[u8]) -> HashMap<String, String> {
    url::form_urlencoded::parse(text).into_owned().collect()
}

/// A debug page for the browser.
fn answer(page: admin::Response) -> worker::Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", page.kind)?;
    headers.set("Content-Security-Policy", admin::POLICY)?;
    headers.set("Cache-Control", "private, no-store")?;
    if let Some(to) = page.location {
        headers.set("Location", &to)?;
    }
    Ok(Response::ok(page.body)?.with_status(page.status).with_headers(headers))
}

/// Plain text for an agent, and a page for a browser. Whoever logged in can log out there.
fn refuse(request: &Request, why: &str, email: &str) -> worker::Result<Response> {
    if request.path() == "/mcp" {
        return Response::error(why, 403);
    }
    let logout = (!email.is_empty()).then_some(LOGOUT);
    answer(admin::refused(why, email, logout))
}

#[event(fetch)]
async fn fetch(mut request: Request, env: Env, context: worker::Context) -> worker::Result<Response> {
    let Some(email) = email(&context).await else {
        return refuse(&request, "Log in through Cloudflare Access first.", "");
    };
    let db = D1 {
        db: env.d1("DB")?,
        jev: env.secret("TYPESAFE_API_KEY").ok().map(|s| s.to_string()),
    };
    let user = match users::find(&db, &email).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            let why = format!("{email} may not use this server. Ask an admin to add you.");
            return refuse(&request, &why, &email);
        }
        Err(e) => return Err(worker::Error::RustError(e.0)),
    };
    let url = request.url()?;
    if from_elsewhere(&request, &url)? {
        return refuse(&request, "This request came from another website.", &email);
    }
    let ctx = Ctx {
        db: &db,
        user,
        logout: Some(LOGOUT),
        now: now(),
    };
    if url.path() == "/mcp" {
        if request.method() != Method::Post {
            return Response::error("method not allowed", 405);
        }
        let message: Value = request.json().await?;
        return match mcp::handle(&ctx, &message).await {
            Some(reply) => Response::from_json(&reply),
            None => Ok(Response::empty()?.with_status(202)),
        };
    }
    let form = match request.method() {
        Method::Get => None,
        Method::Post => Some(pairs(&request.bytes().await?)),
        _ => return Response::error("method not allowed", 405),
    };
    let path = percent_encoding::percent_decode_str(url.path()).decode_utf8_lossy();
    let query = pairs(url.query().unwrap_or("").as_bytes());
    answer(admin::handle(&ctx, &path, &query, form.as_ref()).await)
}
