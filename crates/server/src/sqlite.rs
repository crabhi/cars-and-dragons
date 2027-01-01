//! The storage interface over a local SQLite file.

use crate::Jev;
use dm_core::{Db, Error, Result, Row, Stmt, store};
use rusqlite::types::{Value as Sql, ValueRef};
use rusqlite::{Connection, params_from_iter};
use rusqlite_migration::{M, Migrations};
use serde_json::Value;
use std::cell::RefCell;
use std::time::Instant;

pub struct Sqlite {
    db: RefCell<Connection>,
    jev: Option<Jev>,
    started: Instant,
}

fn err(e: rusqlite::Error) -> Error {
    Error(format!("database: {e}"))
}

fn to_sql(v: &Value) -> Sql {
    match v {
        Value::Null => Sql::Null,
        Value::Bool(b) => Sql::Integer((*b).into()),
        Value::Number(n) => n
            .as_i64()
            .map_or_else(|| Sql::Real(n.as_f64().unwrap_or(0.0)), Sql::Integer),
        Value::String(s) => Sql::Text(s.clone()),
        other => Sql::Text(other.to_string()),
    }
}

fn from_sql(v: ValueRef) -> Value {
    match v {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => i.into(),
        ValueRef::Real(f) => f.into(),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into(),
        ValueRef::Blob(_) => Value::Null,
    }
}

impl Sqlite {
    pub fn open(path: &str) -> Result<Sqlite> {
        let mut db = Connection::open(path).map_err(err)?;
        db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA busy_timeout = 5000;")
            .map_err(err)?;
        Migrations::from_iter(store::MIGRATIONS.iter().map(|sql| M::up(sql)))
            .to_latest(&mut db)
            .map_err(|e| Error(format!("updating the database: {e}")))?;
        Ok(Sqlite {
            db: RefCell::new(db),
            jev: None,
            started: Instant::now(),
        })
    }

    /// Have saved pages checked for contradictions.
    pub fn with_jev(self, jev: Option<Jev>) -> Sqlite {
        Sqlite { jev, ..self }
    }
}

impl Db for Sqlite {
    async fn query(&self, s: Stmt) -> Result<Vec<Row>> {
        let db = self.db.borrow();
        let mut prepared = db.prepare_cached(&s.sql).map_err(err)?;
        let names: Vec<String> = prepared.column_names().map(str::to_string).collect();
        let mut rows = prepared
            .query(params_from_iter(s.params.iter().map(to_sql)))
            .map_err(err)?;
        let mut out = vec![];
        while let Some(row) = rows.next().map_err(err)? {
            let mut map = Row::new();
            for (i, name) in names.iter().enumerate() {
                map.insert(name.clone(), from_sql(row.get_ref(i).map_err(err)?));
            }
            out.push(map);
        }
        Ok(out)
    }

    async fn batch(&self, stmts: Vec<Stmt>) -> Result<()> {
        let mut db = self.db.borrow_mut();
        let tx = db.transaction().map_err(err)?;
        for s in &stmts {
            tx.prepare_cached(&s.sql)
                .and_then(|mut p| p.execute(params_from_iter(s.params.iter().map(to_sql))))
                .map_err(err)?;
        }
        tx.commit().map_err(err)
    }

    fn has_jev(&self) -> bool {
        self.jev.is_some()
    }

    async fn ask_jev(&self, question: &Value) -> Option<Result<Value>> {
        Some(self.jev.as_ref()?.ask(question).await)
    }

    fn clock(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * 1000.0
    }
}
