//! Plays through the tools as an agent would, over the real guide.

use dm_core::{Options, admin, mcp, store};
use dm_server::{Sqlite, context, prepare, read_content};
use serde_json::{Value, json};
use std::collections::HashMap;

struct Table(Sqlite);

impl Table {
    async fn new() -> Table {
        let db = Sqlite::open(":memory:").unwrap();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        prepare(&db, &read_content(&dir).unwrap()).await.unwrap();
        Table(db)
    }

    async fn call(&self, name: &str, args: Value) -> Result<String, String> {
        let message =
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}});
        let reply = mcp::handle(&context(&self.0, Options::default()), &message)
            .await
            .unwrap();
        let text = reply["result"]["content"][0]["text"].as_str().unwrap().to_string();
        if reply["result"]["isError"] == true {
            Err(text)
        } else {
            Ok(text)
        }
    }

    async fn ok(&self, name: &str, args: Value) -> String {
        self.call(name, args).await.unwrap()
    }

    async fn start(&self) -> String {
        let out = self
            .ok(
                "start_campaign",
                json!({"title": "Zlý mlýn", "summary": "Dva hrdinové a mlýn."}),
            )
            .await;
        out.split("ID is ")
            .nth(1)
            .unwrap()
            .split('.')
            .next()
            .unwrap()
            .to_string()
    }
}

#[tokio::test(flavor = "current_thread")]
async fn guide_lookups() {
    let t = Table::new().await;
    let found = t
        .ok("search", json!({"book": "guide", "query": "goblin", "type": "monster"}))
        .await;
    assert!(found.contains("guide:goblin-warrior"), "{found}");
    let first = |s: String| s.lines().next().unwrap_or("").to_string();
    for (query, page) in [
        ("fireball", "guide:fireball |"),
        ("grappled", "guide:grappled"),
        ("opportunity attack", "opportunity-attack"),
        ("zombies", "guide:zombie |"),
    ] {
        let found = first(t.ok("search", json!({"book": "guide", "query": query})).await);
        assert!(found.contains(page), "{query}: {found}");
    }
    let weak = json!({"book": "guide", "type": "monster", "limit": 50, "filters": [{"stat": "cr", "op": "<=", "value": 0.25}]});
    let weak = t.ok("search", weak).await;
    assert!(weak.contains("CR 1/4") && !weak.contains("CR 5,"), "{weak}");
    assert!(
        t.call("read_page", json!({"page": "guide:goblin-warior"}))
            .await
            .unwrap_err()
            .contains("guide:goblin-warrior")
    );
    assert!(
        t.ok("read_page", json!({"page": "guide:goblin-warrior"}))
            .await
            .contains("Scimitar")
    );
}

#[tokio::test(flavor = "current_thread")]
async fn czech_notes() {
    let t = Table::new().await;
    let c = t.start().await;
    let made = t
        .ok(
            "write_page",
            json!({"campaign": c, "title": "Mlynářka Božena Šťastná", "type": "npc",
            "summary": "Mlynářka, která zná tajemství starého mlýna.", "text": "Bojí se goblinů ve sklepě."}),
        )
        .await;
    assert!(made.contains("mlynarka-bozena-stastna"), "{made}");
    for query in [
        "Božena",
        "bozena",
        "Boženy",
        "goblin",
        "goblina",
        "gobliny",
        "mlýn",
        "tajemstvi",
        "stastna",
        "sklep",
    ] {
        let found = t
            .ok("search", json!({"campaign": c, "book": "campaign", "query": query}))
            .await;
        assert!(found.contains("mlynarka-bozena-stastna"), "{query}: {found}");
    }
    // Decomposed letters, as macOS file names have them, give the same page.
    let page = t
        .ok(
            "read_page",
            json!({"campaign": c, "page": "Mlyna\u{301}r\u{30c}ka Božena Šťastná"}),
        )
        .await;
    assert!(page.contains("Bojí se goblinů"));
    assert!(
        t.call(
            "write_page",
            json!({"campaign": c, "title": "Mlynarka Bozena Stastna", "type": "npc", "summary": "x"})
        )
        .await
        .unwrap_err()
        .contains("already is a page")
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_fight() {
    let t = Table::new().await;
    let c = t.start().await;
    let copied = t
        .ok(
            "copy_page",
            json!({"campaign": c, "from": "guide:goblin-warrior", "title": "Goblin", "count": 2}),
        )
        .await;
    assert!(copied.contains("goblin-1, goblin-2"), "{copied}");
    t.ok(
        "write_page",
        json!({"campaign": c, "title": "Mira", "type": "character", "summary": "Elf ranger.",
        "stats": "{\"ac\": 15, \"hp\": 12, \"abilities\": {\"dex\": 16}}"}),
    )
    .await;
    let map = t
        .ok(
            "edit_map",
            json!({"campaign": c, "map": "sklep", "title": "Sklep", "changes": [
            {"op": "new", "width": 10, "height": 6}, {"op": "room", "from": "A1", "to": "J6"},
            {"op": "place", "page": "goblin-1", "at": "C3"}, {"op": "place", "page": "mira", "at": "H3"}]}),
        )
        .await;
    assert!(map.contains("goblin-1 at C3"), "{map}");
    // A failing change saves nothing.
    let failed = t
        .call(
            "edit_map",
            json!({"campaign": c, "map": "sklep", "changes": [
            {"op": "place", "page": "goblin-1", "at": "D3"}, {"op": "place", "page": "nobody", "at": "E3"}]}),
        )
        .await
        .unwrap_err();
    assert!(failed.contains("change 2 failed"), "{failed}");
    let far = t
        .ok(
            "measure",
            json!({"campaign": c, "map": "sklep", "from": "goblin-1", "to": "mira"}),
        )
        .await;
    assert!(far.contains("25 feet") && far.contains("clear"), "{far}");
    let plan = |attack: &str| json!({"campaign": c, "kind": "attack", "actor": "goblin-1", "target": "mira", "attack": attack});
    let bow: Value = serde_json::from_str(&t.ok("evaluate_action", plan("shortbow")).await).unwrap();
    assert_eq!(
        (&bow["succeeds_on_total"], &bow["distance_feet"], &bow["measured_on"]),
        (&json!(15), &json!(25), &json!("sklep"))
    );
    assert!(t.ok("evaluate_action", plan("scimitar")).await.contains("out of reach"));
    let roll = t
        .ok(
            "roll",
            json!({"campaign": c, "dice": "1d20+4", "reason": "útok", "target": 15}),
        )
        .await;
    assert!(roll.contains("against 15"), "{roll}");
    let hurt = t
        .ok(
            "update_stats",
            json!({"campaign": c, "page": "goblin-1", "add": {"hp": -7}, "set": {"conditions": ["prone"]}}),
        )
        .await;
    assert!(hurt.contains("hp: 10 -> 3"), "{hurt}");
    let other = t.ok("read_page", json!({"campaign": c, "page": "goblin-2"})).await;
    assert!(
        other.contains("\"hp\":10") && other.contains("Copied from: guide:goblin-warrior"),
        "{other}"
    );
    assert!(
        t.call(
            "update_stats",
            json!({"campaign": c, "page": "guide:goblin-warrior", "set": {"hp": 1}})
        )
        .await
        .unwrap_err()
        .contains("copy_page")
    );

    // Looking up a rule during a campaign lists the campaign's own pages about it, and nobody else's.
    t.ok(
        "write_page",
        json!({"campaign": c, "page": "mira", "text": "Bojí se [[guide:goblin-warrior|goblinů]]."}),
    )
    .await;
    let rule = t
        .ok("read_page", json!({"campaign": c, "page": "guide:goblin-warrior"}))
        .await;
    assert!(rule.contains("Linked from: goblin-1, goblin-2, mira"), "{rule}");
    let other = t.start().await;
    let rule = t
        .ok("read_page", json!({"campaign": other, "page": "guide:goblin-warrior"}))
        .await;
    assert!(!rule.contains("mira"), "{rule}");

    let drawn = admin::handle(
        &context(&t.0, Options::default()),
        &format!("/page/{c}/sklep"),
        &HashMap::new(),
        None,
    )
    .await;
    assert!(drawn.body.contains("<svg") && drawn.body.contains("<b>1</b> goblin-1 at C3"));

    // Every call is in one numbered sequence, and changes point to the call that made them.
    let ctx = context(&t.0, Options::default());
    let export = admin::handle(&ctx, &format!("/export/{c}"), &HashMap::new(), None).await;
    let export: Value = serde_json::from_str(&export.body).unwrap();
    let calls = export["calls"].as_array().unwrap();
    assert!(calls.iter().enumerate().all(|(i, call)| call["seq"] == i as i64 + 1));
    assert!(calls.iter().any(|call| call["failed"] == 1));
    let change = export["changes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["action"] == "stats")
        .unwrap();
    let made_by = &calls[change["seq"].as_u64().unwrap() as usize - 1];
    assert_eq!(made_by["tool"], "update_stats");
}

#[tokio::test(flavor = "current_thread")]
async fn campaigns_stay_apart() {
    let t = Table::new().await;
    let (a, b) = (t.start().await, t.start().await);
    t.ok(
        "write_page",
        json!({"campaign": a, "title": "Tajemství", "type": "thread", "summary": "Jen pro A."}),
    )
    .await;
    assert!(
        t.ok(
            "search",
            json!({"campaign": b, "book": "campaign", "query": "tajemství"})
        )
        .await
        .starts_with("Nothing")
    );
    assert!(
        t.call("read_page", json!({"campaign": b, "page": "tajemstvi"}))
            .await
            .is_err()
    );
    let typo = format!("{}x", a);
    assert!(
        t.call("roll", json!({"campaign": typo, "dice": "1d20", "reason": "x"}))
            .await
            .unwrap_err()
            .contains(&a)
    );
    assert!(
        t.call(
            "roll",
            json!({"campaign": a, "dice": "1d20", "reason": "x", "bonus": 2})
        )
        .await
        .unwrap_err()
        .contains("no argument")
    );
    let mut stranger = context(&t.0, Options::default());
    stranger.owner = "someone else".into();
    assert!(store::campaign(&stranger, &a).await.is_err());
    assert_eq!(
        admin::handle(&stranger, &format!("/log/{a}"), &HashMap::new(), None)
            .await
            .status,
        400
    );
}

#[tokio::test(flavor = "current_thread")]
async fn admin_edits_survive_a_new_import() {
    let t = Table::new().await;
    let ctx = context(&t.0, Options::default());
    let form: HashMap<String, String> = [
        ("title", "Zombie"),
        ("type", "monster"),
        ("summary", "Pomalá <b>mrtvola</b>."),
        ("text", "x"),
        ("stats", "{}"),
    ]
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .into();
    let saved = admin::handle(&ctx, "/page/guide/zombie", &HashMap::new(), Some(&form)).await;
    assert!(saved.status == 200 && !saved.body.contains("<b>mrtvola"));
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    assert_eq!(prepare(&t.0, &read_content(&dir).unwrap()).await.unwrap(), 0);
    assert!(
        t.ok("read_page", json!({"page": "guide:zombie"}))
            .await
            .contains("mrtvola")
    );
}

/// Links in the shipped books must lead somewhere, whoever reads them.
#[tokio::test(flavor = "current_thread")]
async fn content_links_work() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let pages = read_content(&dir).unwrap();
    let known: std::collections::HashSet<String> = pages.iter().map(|p| p.reference()).collect();
    let mut broken = vec![];
    for p in &pages {
        assert!(!p.summary.is_empty() && !p.title.is_empty(), "{}", p.reference());
        let mut targets = dm_core::text::links(&p.body);
        for o in p.stats["map"]["objects"].as_array().into_iter().flatten() {
            targets.push(o["page"].as_str().unwrap_or("").to_string());
        }
        broken.extend(
            targets
                .into_iter()
                .filter(|l| !known.contains(l))
                .map(|l| format!("{} -> {l}", p.reference())),
        );
    }
    assert!(broken.is_empty(), "{broken:#?}");
}
