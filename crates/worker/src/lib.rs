//! The Cloudflare shell: the same core over D1.

use dm_core::{Ctx, Error, Options, Result, Row, Stmt, mcp};
use serde_json::Value;
use wasm_bindgen::JsValue;
use worker::{D1Database, D1PreparedStatement, Env, Request, Response, event};

struct D1(D1Database);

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
        self.0.prepare(&s.sql).bind(&params).map_err(err)
    }
}

impl dm_core::Db for D1 {
    async fn query(&self, s: Stmt) -> Result<Vec<Row>> {
        self.prepare(&s)?.all().await.and_then(|r| r.results()).map_err(err)
    }

    async fn batch(&self, stmts: Vec<Stmt>) -> Result<()> {
        let all = stmts.iter().map(|s| self.prepare(s)).collect::<Result<Vec<_>>>()?;
        self.0.batch(all).await.map(|_| ()).map_err(err)
    }
}

#[event(fetch)]
async fn fetch(mut request: Request, env: Env, _: worker::Context) -> worker::Result<Response> {
    if request.path() != "/mcp" || request.method() != worker::Method::Post {
        return Response::error("not found", 404);
    }
    let db = D1(env.d1("DB")?);
    let ctx = Ctx {
        db: &db,
        owner: "trial".into(),
        now: worker::Date::now().to_string(),
        options: Options::default(),
    };
    let message: Value = request.json().await?;
    match mcp::handle(&ctx, &message).await {
        Some(reply) => Response::from_json(&reply),
        None => Ok(Response::empty()?.with_status(202)),
    }
}
