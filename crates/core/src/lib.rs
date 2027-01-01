//! Tools that turn an MCP-capable agent into a dungeon master.
//!
//! Nothing here touches the network, the clock or the file system. The shell
//! around it (the standalone server, or a Worker) provides a [`Db`] and the time.
#![allow(async_fn_in_trait)] // Futures stay on one thread in both shells.

pub mod action;
pub mod admin;
pub mod content;
pub mod dice;
pub mod fight;
pub mod jev;
pub mod map;
pub mod mcp;
pub mod place;
pub mod rules;
pub mod store;
mod svg;
pub mod text;
pub mod tools;
pub mod users;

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

    /// Send a question to the decision model Jev. None if this host has no key for it.
    async fn ask_jev(&self, _question: &Value) -> Option<Result<Value>> {
        None
    }

    /// Whether this host has a key for Jev.
    fn has_jev(&self) -> bool {
        false
    }

    /// Milliseconds on any steady clock, to time that question.
    fn clock(&self) -> f64 {
        0.0
    }
}

/// Everything a request needs besides its own arguments.
pub struct Ctx<'a, D: Db> {
    pub db: &'a D,
    /// Who is asking. They own the campaigns they start, and the log names them.
    pub user: users::User,
    /// Where a browser logs out, if this host has a login.
    pub logout: Option<&'static str>,
    /// RFC 3339 time of the request.
    pub now: String,
}
