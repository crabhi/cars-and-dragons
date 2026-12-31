//! Plays through the tools as an agent would, over the real guide.

use dm_core::{admin, mcp, store};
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

    /// Adds the reason that every tool but the dice takes on the call itself.
    async fn call(&self, name: &str, mut args: Value) -> Result<String, String> {
        if !name.starts_with("roll") {
            args["reason"] = "test".into();
        }
        self.raw(name, args).await
    }

    async fn raw(&self, name: &str, args: Value) -> Result<String, String> {
        let message =
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}});
        let reply = mcp::handle(&context(&self.0), &message).await.unwrap();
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
        t.call("read_page", json!({"pages": ["guide:goblin-warior"]}))
            .await
            .unwrap_err()
            .contains("guide:goblin-warrior")
    );
    assert!(
        t.ok("read_page", json!({"pages": ["guide:goblin-warrior"]}))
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
            json!({"campaign": c, "pages": ["Mlyna\u{301}r\u{30c}ka Božena Šťastná"]}),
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
    let hit = |attack: &str| json!({"campaign": c, "actions": [{"kind": "attack", "actor": "goblin-1", "target": "mira", "attack": attack, "reason": "útok"}]});
    let bow = t.ok("roll_action", hit("shortbow")).await;
    assert!(bow.contains("against AC 15"), "{bow}");
    let sheet = t.ok("read_page", json!({"campaign": c, "pages": ["mira"]})).await;
    let unhurt = sheet.contains("\"hp\":12");
    assert_eq!(bow.contains("mira hp: 12 -> "), !unhurt, "{bow} {sheet}");
    assert!(
        t.call("roll_action", hit("scimitar"))
            .await
            .unwrap_err()
            .contains("out of reach")
    );
    let rolls = json!({"campaign": c, "rolls": [{"dice": "1d20+4", "reason": "a", "target": 15}, {"dice": "2d6", "reason": "b"}]});
    let rolls = t.ok("roll", rolls).await;
    assert!(rolls.contains("against 15") && rolls.contains("\n2. 2d6 = "), "{rolls}");
    let moved = t
        .ok(
            "edit_map",
            json!({"campaign": c, "map": "sklep", "changes": [{"op": "place", "page": "goblin-1", "at": "G3"}]}),
        )
        .await;
    assert_eq!(moved, "Saved sklep.\ngoblin-1 (1): C3 -> G3");
    let hurt = t
        .ok(
            "update_stats",
            json!({"campaign": c, "page": "goblin-1", "add": {"hp": -7}, "set": {"conditions": ["prone"]}}),
        )
        .await;
    assert!(hurt.contains("hp: 10 -> 3"), "{hurt}");
    let other = t.ok("read_page", json!({"campaign": c, "pages": ["goblin-2"]})).await;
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
        .ok("read_page", json!({"campaign": c, "pages": ["guide:goblin-warrior"]}))
        .await;
    assert!(rule.contains("Linked from: goblin-1, goblin-2, mira"), "{rule}");
    let other = t.start().await;
    let rule = t
        .ok(
            "read_page",
            json!({"campaign": other, "pages": ["guide:goblin-warrior"]}),
        )
        .await;
    assert!(!rule.contains("mira"), "{rule}");

    let drawn = admin::handle(&context(&t.0), &format!("/page/{c}/sklep"), &HashMap::new(), None).await;
    assert!(drawn.body.contains("<svg") && drawn.body.contains("<b>1</b> goblin-1 at G3"));

    // Every call is in one numbered sequence, and changes point to the call that made them.
    let ctx = context(&t.0);
    let export = admin::handle(&ctx, &format!("/export/{c}"), &HashMap::new(), None).await;
    let export: Value = serde_json::from_str(&export.body).unwrap();
    let calls = export["calls"].as_array().unwrap();
    assert!(calls.iter().enumerate().all(|(i, call)| call["seq"] == i as i64 + 1));
    assert!(calls.iter().any(|call| call["failed"] == 1));
    let change = export["changes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["action"] == "stats" && w["slug"] == "goblin-1")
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
        t.call("read_page", json!({"campaign": b, "pages": ["tajemstvi"]}))
            .await
            .is_err()
    );
    let typo = format!("{}x", a);
    assert!(
        t.call(
            "roll",
            json!({"campaign": typo, "rolls": [{"dice": "1d20", "reason": "x"}]})
        )
        .await
        .unwrap_err()
        .contains(&a)
    );
    assert!(
        t.call(
            "roll",
            json!({"campaign": a, "rolls": [{"dice": "1d20", "reason": "x"}], "bonus": 2})
        )
        .await
        .unwrap_err()
        .contains("no argument")
    );
    let mut stranger = context(&t.0);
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
    let ctx = context(&t.0);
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
        t.ok("read_page", json!({"pages": ["guide:zombie"]}))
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

/// The story belongs to the campaign once it starts, and other stories stay out of sight.
#[tokio::test(flavor = "current_thread")]
async fn a_story_becomes_the_campaigns_own() {
    let t = Table::new().await;
    let started = t
        .ok(
            "start_campaign",
            json!({"title": "Mill", "summary": "Two heroes.", "story": "stories:silent-mill"}),
        )
        .await;
    let c = started.split("ID is ").nth(1).unwrap().split('.').next().unwrap();
    assert!(
        started.contains("- silent-mill/odo |")
            && started.contains("everyone reaches level 2")
            && started.contains("next_time"),
        "{started}"
    );
    let all = t
        .ok(
            "read_page",
            json!({"campaign": c, "pages": ["silent-mill/*", "guide:zombie"]}),
        )
        .await;
    assert!(all.contains("# Reeve Hilde") && all.contains("[[silent-mill/odo]]") && all.contains("# Zombie"));
    assert!(!all.contains("[[stories:silent-mill"));
    assert!(!all.contains("\"map\":"), "pages without a map must not get one");
    t.ok(
        "write_page",
        json!({"campaign": c, "page": "silent-mill/odo", "summary": "Confessed and sober."}),
    )
    .await;
    let found = t
        .ok("search", json!({"campaign": c, "book": "campaign", "query": "miller"}))
        .await;
    assert!(found.contains("Confessed and sober"), "{found}");
    assert!(
        t.call("search", json!({"campaign": c, "book": "stories", "query": "barrow"}))
            .await
            .unwrap_err()
            .contains("own copy")
    );
    let shared = t.ok("read_page", json!({"pages": ["stories:silent-mill/odo"]})).await;
    assert!(!shared.contains("Confessed"));
    t.ok(
        "update_stats",
        json!({"campaign": c, "page": "campaign", "set": {"end_of_session.level.answer": "Session 1: level 2, told."}}),
    )
    .await;
    let broken = t
        .ok(
            "write_page",
            json!({"campaign": c, "title": "Session 1", "type": "session", "summary": "x", "text": "See [[hilde]] and [[campaign]]."}),
        )
        .await;
    assert!(broken.contains("hilde (did you mean silent-mill/hilde?)"), "{broken}");
    assert!(!broken.contains("campaign"), "{broken}");
}

#[tokio::test(flavor = "current_thread")]
async fn turns_of_a_fight() {
    let t = Table::new().await;
    let c = t.start().await;
    let fight = |action: &str, who: Value| json!({"campaign": c, "action": action, "who": who});
    t.ok("copy_page", json!({"campaign": c, "from": "stories:heroes/tilly"}))
        .await;
    t.ok(
        "edit_map",
        json!({"campaign": c, "map": "arena", "changes": [{"op": "new", "width": 8, "height": 8}, {"op": "fill", "from": "A1", "to": "H8", "terrain": "."}, {"op": "place", "page": "tilly", "at": "A1"}]}),
    )
    .await;
    let copied = t
        .ok(
            "copy_page",
            json!({"campaign": c, "from": "guide:giant-rat", "title": "Rat", "count": 2, "set": {"hp": 3}, "map": "arena", "at": ["B2", "C2"]}),
        )
        .await;
    assert!(
        copied.contains("hp: 7 -> 3") && copied.contains("rat-2 (3) at C2"),
        "{copied}"
    );
    assert!(t.call("fight", fight("next", json!([]))).await.is_err());
    let begun = t.ok("fight", fight("start", json!(["tilly", "rat-1", "rat-2"]))).await;
    assert!(
        begun.contains("Rat 1, Rat 2: ") && begun.contains("Tilly: ") && begun.contains("Round 1."),
        "{begun}"
    );
    assert!(t.call("fight", fight("start", json!(["tilly"]))).await.is_err());
    let turn = |s: &str| {
        s.split("It is the turn of ")
            .nth(1)
            .unwrap()
            .split('.')
            .next()
            .unwrap()
            .to_string()
    };
    let second = t.ok("fight", fight("next", json!([]))).await;
    assert_ne!(turn(&begun), turn(&second));
    let third = t.ok("fight", fight("next", json!([]))).await;
    assert!(third.contains("Round 2.") && turn(&third) == turn(&begun), "{third}");
    // A newcomer does not change whose turn it is.
    t.ok("copy_page", json!({"campaign": c, "from": "guide:wolf"})).await;
    let joined = t.ok("fight", fight("join", json!(["wolf"]))).await;
    assert_eq!(turn(&joined), turn(&third), "{joined}");
    let left = t.ok("fight", fight("leave", json!(["wolf"]))).await;
    assert_eq!(turn(&left), turn(&third), "{left}");
    // Creatures at 0 hit points are passed over; characters are not.
    for page in ["rat-1", "rat-2", "tilly"] {
        t.ok(
            "update_stats",
            json!({"campaign": c, "page": page, "set": {"hp": 0}, "add": {"conditions": "prone"}}),
        )
        .await;
    }
    for _ in 0..2 {
        let now = t.ok("fight", fight("next", json!([]))).await;
        assert!(turn(&now) == "Tilly" && now.contains("death saving throw"), "{now}");
    }
    t.ok(
        "update_stats",
        json!({"campaign": c, "page": "tilly", "remove": {"conditions": "Prone"}}),
    )
    .await;
    assert!(t.call("fight", fight("end", json!(["tilly"]))).await.is_err());
    let over = t.ok("fight", fight("end", json!(["rat-1"]))).await;
    assert!(
        over.contains("Removed: rat-1") && over.contains("(rat-2)") && over.contains("arena"),
        "{over}"
    );
    let map = t.ok("view_map", json!({"campaign": c, "map": "arena"})).await;
    assert!(!map.contains("rat-1") && map.contains("3 = rat-2 at C2"), "{map}");
    t.ok("fight", fight("start", json!(["tilly"]))).await;
}

#[tokio::test(flavor = "current_thread")]
async fn actions_use_the_pages() {
    let t = Table::new().await;
    let c = t.start().await;
    t.ok("copy_page", json!({"campaign": c, "from": "stories:heroes/ilse"}))
        .await;
    t.ok(
        "copy_page",
        json!({"campaign": c, "from": "guide:zombie", "title": "Zombie", "count": 3, "set": {"hp": 100}}),
    )
    .await;
    let act = |actions: Value| json!({"campaign": c, "actions": actions});
    let group = t
        .ok("roll_action", act(json!([{"kind": "spell", "actor": "sister-ilse", "spell": "guide:fireball", "target": ["zombie-1", "zombie-2", "zombie-3"], "reason": "oheň"}])))
        .await;
    assert_eq!(group.matches("against DC 13").count(), 3, "{group}");
    assert_eq!(group.matches("saved.").count(), 3, "{group}");
    // Hits on the same target add up within one call.
    let missile = json!({"kind": "spell", "actor": "sister-ilse", "spell": "magic-missile", "target": ["zombie-1", "zombie-1"], "reason": "x"});
    let twice = t.ok("roll_action", act(json!([missile]))).await;
    let hp: Vec<&str> = twice
        .split("hp: ")
        .skip(1)
        .map(|p| p.split(',').next().unwrap())
        .collect();
    assert_eq!(hp[0].split(" -> ").nth(1), hp[1].split(" -> ").next(), "{twice}");
    // One mistake and nothing is rolled or saved.
    let failed = t
        .call("roll_action", act(json!([missile, {"kind": "check", "actor": "sister-ilse", "skill": "cooking", "dc": 10, "reason": "x"}])))
        .await
        .unwrap_err();
    assert!(failed.contains("action 2, so nothing was rolled"), "{failed}");
    let unexplained = json!({"kind": "check", "actor": "sister-ilse", "skill": "insight", "dc": 10});
    assert!(
        t.call("roll_action", act(json!([unexplained])))
            .await
            .unwrap_err()
            .contains("reason")
    );
    let check = json!({"kind": "check", "actor": "sister-ilse", "skill": "insight", "dc": 10, "reason": "x"});
    assert!(t.ok("roll_action", act(json!([check]))).await.contains("+5"));
}

#[tokio::test(flavor = "current_thread")]
async fn changes_need_a_reason_and_reading_does_not() {
    let t = Table::new().await;
    let c = t.start().await;
    assert!(
        t.raw("read_page", json!({"campaign": c, "pages": ["campaign"]}))
            .await
            .is_ok()
    );
    let set = json!({"campaign": c, "page": "campaign", "set": {"day": 2}});
    assert!(
        t.raw("update_stats", set)
            .await
            .unwrap_err()
            .contains("\"reason\" is missing")
    );
}
