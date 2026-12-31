//! MCP over stateless streamable HTTP: one JSON-RPC message in, at most one out.

use crate::{Ctx, Db, Options, tools};
use serde_json::{Value, json};

const VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26"];

pub const INSTRUCTIONS: &str = "\
You are the dungeon master of a Dungeons & Dragons game, and these tools are your table: rulebooks, \
stories, notes, maps and dice. You talk to the players directly, in their language. They only see \
what you say, never your tool calls.

Before the first scene, read guide:dungeon-mastering. It is short and explains how to run the game, \
with links to details you can look up when you need them.

- Players returning to a game: list_campaigns, then search the campaign notes to remember where you were.
- Players starting a game: search stories for one that suits them, or make up your own, then start_campaign.
- Rules, monsters, spells and items: search the guide, in English.
- All dice are rolled with the roll tool, and its results stand.
- Your memory is the campaign notes. Write down what happens as you play; anything unwritten may be lost.";

pub async fn handle<D: Db>(ctx: &Ctx<'_, D>, message: &Value) -> Option<Value> {
    let id = message.get("id").filter(|i| !i.is_null())?;
    let params = &message["params"];
    let result = match message["method"].as_str().unwrap_or("") {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or("");
            let version = if VERSIONS.contains(&asked) { asked } else { VERSIONS[0] };
            Ok(json!({
                "protocolVersion": version,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "dungeon-master", "title": "Dungeon Master", "version": env!("CARGO_PKG_VERSION")},
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools::list(ctx.options)})),
        "tools/call" => {
            let called = tools::call(ctx, params["name"].as_str().unwrap_or(""), &params["arguments"]).await;
            let (text, failed) = match called {
                Ok(t) => (t, false),
                Err(e) => (format!("Error: {}", e.0), true),
            };
            Ok(json!({"content": [{"type": "text", "text": text}], "isError": failed}))
        }
        other => Err(json!({"code": -32601, "message": format!("unknown method {other}")})),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
    })
}

/// How large the tool list is, since every request of an agent carries it.
pub fn tool_list_size(options: Options) -> usize {
    tools::list(options).to_string().len()
}
