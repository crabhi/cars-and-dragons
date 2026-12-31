//! Tools that turn an MCP-capable agent into a dungeon master.
//!
//! Nothing here touches the network, the clock or the file system. The shell
//! around it (the standalone server, or a Worker) provides a [`Db`] and the time.
#![allow(async_fn_in_trait)] // Futures stay on one thread in both shells.

pub mod admin;
pub mod content;
pub mod dice;
pub mod map;
pub mod mcp;
pub mod rules;
pub mod store;
mod svg;
pub mod text;
pub mod tools;

use serde_json::{Map, Value};

pub type Row = Map<String, Value>;

/// An error the agent (or admin) can act on. The text is shown to them as is.
#[derive(Debug, Clone, PartialEq)]
pub struct Error(pub String);

impl<T: Into<String>> From<T> for Error {
    fn from(text: T) -> Self {
        Error(text.into())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone)]
pub struct Stmt {
    pub sql: String,
    pub params: Vec<Value>,
}

pub fn stmt(sql: &str, params: Vec<Value>) -> Stmt {
    Stmt {
        sql: sql.into(),
        params,
    }
}

/// SQLite as both D1 and a local file can offer it: single statements, and
/// batches that apply completely or not at all. There are no interactive
/// transactions because D1 has none.
pub trait Db {
    async fn query(&self, stmt: Stmt) -> Result<Vec<Row>>;
    async fn batch(&self, stmts: Vec<Stmt>) -> Result<()>;
}

/// Everything a request needs besides its own arguments.
pub struct Ctx<'a, D: Db> {
    pub db: &'a D,
    /// Whose campaigns this request may touch.
    pub owner: String,
    /// RFC 3339 time of the request.
    pub now: String,
    pub options: Options,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Offer an optional `why` argument on every tool, stored in the log.
    pub rationale: bool,
}
