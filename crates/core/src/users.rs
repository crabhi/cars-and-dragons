//! Who may use the server. The host proves who someone is; the table says whether they may come in.

use crate::{Ctx, Db, Result, Row, Stmt, stmt, store};
use serde_json::{Value, json};

/// The scope under which the log keeps the history of users. No book or campaign can have it.
pub const USERS: &str = "users";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    /// Also sees the debug pages and manages the users.
    Admin,
    Player,
}

impl Role {
    pub const ALL: [Role; 2] = [Role::Player, Role::Admin];

    pub fn name(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::Player => "player",
        }
    }

    pub fn from_name(name: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    /// Empty when the server itself is at work, such as when it loads the books.
    pub email: String,
    pub role: Role,
}

fn clean(email: &str) -> String {
    email.trim().to_lowercase()
}

/// The user with this proven address, if someone has added them.
pub async fn find<D: Db>(db: &D, email: &str) -> Result<Option<User>> {
    let email = clean(email);
    if email.is_empty() {
        return Ok(None);
    }
    let rows = db
        .query(stmt(
            "SELECT role FROM users WHERE email = ?",
            vec![email.as_str().into()],
        ))
        .await?;
    let role = rows.first().and_then(|r| Role::from_name(r["role"].as_str()?));
    Ok(role.map(|role| User { email, role }))
}

pub async fn all<D: Db>(db: &D) -> Result<Vec<Row>> {
    db.query(stmt("SELECT * FROM users ORDER BY email", vec![])).await
}

fn admin<D: Db>(ctx: &Ctx<'_, D>, email: &str) -> Result<()> {
    if ctx.user.role != Role::Admin {
        return Err("Only admins can change users.".into());
    }
    // So there is always an admin left.
    if ctx.user.email == email {
        return Err("You cannot change or remove yourself. Ask another admin.".into());
    }
    Ok(())
}

fn logged<D: Db>(ctx: &Ctx<'_, D>, email: &str, action: &str, change: Value) -> Stmt {
    store::log(ctx, USERS, email, None, action, &change)
}

/// Add a user, or give one another role.
pub async fn set<D: Db>(ctx: &Ctx<'_, D>, email: &str, role: &str) -> Result<()> {
    let email = clean(email);
    admin(ctx, &email)?;
    let role = Role::from_name(role).ok_or("There is no such role.")?;
    let whole = email
        .split_once('@')
        .is_some_and(|(name, host)| !name.is_empty() && !host.is_empty() && !host.contains('@'));
    if !whole || email.contains(char::is_whitespace) {
        return Err(format!("\"{email}\" is not an e-mail address.").into());
    }
    let (action, change) = match find(ctx.db, &email).await? {
        Some(old) if old.role == role => return Ok(()),
        Some(old) => ("change", json!({"role": {"from": old.role.name(), "to": role.name()}})),
        None => ("add", json!({"role": {"from": null, "to": role.name()}})),
    };
    let save = stmt(
        "INSERT INTO users (email, role, added) VALUES (?, ?, ?) ON CONFLICT (email) DO UPDATE SET role = excluded.role",
        vec![email.as_str().into(), role.name().into(), ctx.now.as_str().into()],
    );
    ctx.db.batch(vec![save, logged(ctx, &email, action, change)]).await
}

/// Their campaigns stay, and are theirs again if they are added again.
pub async fn remove<D: Db>(ctx: &Ctx<'_, D>, email: &str) -> Result<()> {
    let email = clean(email);
    admin(ctx, &email)?;
    let old = find(ctx.db, &email).await?.ok_or("There is no such user.")?;
    let gone = stmt("DELETE FROM users WHERE email = ?", vec![email.as_str().into()]);
    let change = json!({"role": {"from": old.role.name(), "to": null}});
    ctx.db.batch(vec![gone, logged(ctx, &email, "remove", change)]).await
}
