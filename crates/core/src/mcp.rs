//! MCP over stateless streamable HTTP: one JSON-RPC message in, at most one out.

use crate::{Ctx, Db, tools};
use serde_json::{Value, json};

const VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26"];

pub const INSTRUCTIONS: &str = "\
You are the dungeon master of a Dungeons & Dragons game, and these tools are your table: rulebooks, \
stories, notes, maps and dice. You talk to the players directly, in their language. They only see \
what you say, never your tool calls.

Call open_game before you say anything. It tells you how to run the game and gives you the campaign to continue, or the \
stories to choose from. For a new game, call start_campaign as soon as the players agree on a story. It copies the story \
into the campaign notes, where you change it freely as you play.

- Rules, monsters, spells and items: search the guide, in English.
- roll_action rolls attacks, checks, saves and spells from the stats on the pages; roll rolls plain dice, also when \
you want chance to decide something unforeseen. Results stand.
- When a fight breaks out, use the fight tool. It rolls initiative and says whose turn it is.
- Roll whenever a hero tries something that could fail and the failure would matter, also when talking someone round.
- Players wait while you work, so speak before you call a tool. With a roll: one sentence on the attempt, one \
roll_action, then the result and the question; save in the next turn without a roll. Without one: tell what happens, save \
it with save_event, and end with a short question. Words between two calls do not reach the players.
- If you can start background agents, let them do the slow work: preparing the next scene, writing up the session. \
See guide:craft/helpers.
- Speak in short, plain sentences without formatting: the players may be listening rather than reading.";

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
        "tools/list" => Ok(json!({"tools": tools::list()})),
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
pub fn tool_list_size() -> usize {
    tools::list().to_string().len()
}
