//! The Cloudflare shell: the same core over D1.

use dm_core::{Ctx, Error, Result, Row, Stmt, mcp};
use futures_util::future::{Either, select};
use serde_json::Value;
use std::pin::pin;
use std::time::Duration;
use wasm_bindgen::JsValue;
use worker::{
    AbortController, D1Database, D1PreparedStatement, Date, Delay, Env, Fetch, Headers, Method, Request, RequestInit,
    Response, event,
};

struct D1 {
    db: D1Database,
    /// The key of the decision model Jev, if the secret is set.
    jev: Option<String>,
}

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

    async fn ask_jev(&self, question: &Value) -> Option<Result<Value>> {
        let answer = jev(self.jev.as_ref()?, question).await;
        Some(answer.map_err(|e| Error(format!("Jev did not answer: {e}"))))
    }

    fn clock(&self) -> f64 {
        Date::now().as_millis() as f64
    }
}

#[event(fetch)]
async fn fetch(mut request: Request, env: Env, _: worker::Context) -> worker::Result<Response> {
    if request.path() != "/mcp" || request.method() != Method::Post {
        return Response::error("not found", 404);
    }
    let db = D1 {
        db: env.d1("DB")?,
        jev: env.secret("TYPESAFE_API_KEY").ok().map(|s| s.to_string()),
    };
    let ctx = Ctx {
        db: &db,
        owner: "trial".into(),
        now: Date::now().to_string(),
    };
    let message: Value = request.json().await?;
    match mcp::handle(&ctx, &message).await {
        Some(reply) => Response::from_json(&reply),
        None => Ok(Response::empty()?.with_status(202)),
    }
}
