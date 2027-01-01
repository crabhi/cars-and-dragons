//! Plays through the tools as an agent would, over the real guide.

use dm_core::users::{self, Role};
use dm_core::{Ctx, Db, admin, mcp, stmt, store};
use dm_server::{DEV_USER, Jev, Sqlite, prepare, read_content};
use serde_json::{Value, json};
use std::collections::HashMap;

struct Table(Sqlite);

fn context(db: &Sqlite) -> Ctx<'_, Sqlite> {
    dm_server::context(db, DEV_USER, Role::Admin)
}

impl Table {
    async fn new() -> Table {
        Table::with(None).await
    }

    async fn with(jev: Option<Jev>) -> Table {
        let db = Sqlite::open(":memory:").unwrap().with_jev(jev);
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
    assert!(drawn.body.contains("<svg") && drawn.body.contains("title=\"goblin-1\""));
    assert!(
        drawn.body.contains("Live map") && drawn.body.contains("<small>G3, HP"),
        "{}",
        drawn.body
    );
    let log = async |q: &[(&str, &str)]| {
        let q = q.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        admin::handle(&context(&t.0), &format!("/log/{c}"), &q, None).await.body
    };
    assert!(log(&[]).await.contains("class=row"));
    assert!(!log(&[("tool", "fight")]).await.contains("<b class=\"small\">Edit map"));
    assert!(log(&[("find", "nothing like this")]).await.contains("No call matches"));
    let call = admin::handle(&context(&t.0), &format!("/log/{c}/1"), &HashMap::new(), None).await;
    assert!(call.status == 200 && call.body.contains("What the agent sent"));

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
    let mut other = context(&t.0);
    other.user.email = "other@example.com".into();
    assert!(store::campaign(&other, &a).await.is_err());
    let look = |path: &str| path.replace('A', &a);
    // Another player sees no debug page at all, and another admin sees every campaign.
    for (role, status) in [(Role::Admin, 200), (Role::Player, 403)] {
        other.user.role = role;
        for path in [
            "",
            "log/A",
            "log/A/1",
            "book/A",
            "export/A",
            "page/A/campaign",
            "edit/A/campaign",
            "users",
            "checks",
        ] {
            other.logout = None;
            let answer = admin::handle(&other, &look(path), &HashMap::new(), None).await;
            assert!(!answer.body.contains("Log out"), "{path}");
            other.logout = Some("/leave");
            let answer = admin::handle(&other, &look(path), &HashMap::new(), None).await;
            assert!(
                path.starts_with("export") && role == Role::Admin
                    || answer
                        .body
                        .contains("other@example.com</small><a class=button href=\"/leave\">Log out"),
                "{path}"
            );
            assert_eq!(answer.status, status, "{path}");
            assert_eq!(
                answer.body.contains("Zlý mlýn"),
                role == Role::Admin && !["users", "checks"].contains(&path),
                "{path}"
            );
        }
    }
    let form = HashMap::new();
    for path in ["edit/A/campaign", "users"] {
        assert_eq!(admin::handle(&other, &look(path), &form, Some(&form)).await.status, 403);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn admin_edits_survive_a_new_import() {
    let t = Table::new().await;
    let ctx = context(&t.0);
    let open = |path: &'static str| {
        let ctx = &ctx;
        async move { admin::handle(ctx, path, &HashMap::new(), None).await.body }
    };
    let editor = open("/edit/guide/zombie").await;
    assert!(
        editor.contains("hp: 15") && editor.contains("**Undead Fortitude"),
        "{editor}"
    );
    let version = |html: &str| html.split("name=version value=\"").nth(1).unwrap()[..16].to_string();
    let mut form: HashMap<String, String> = [
        ("version", version(&editor).as_str()),
        ("title", "Zombie"),
        ("type", "monster"),
        ("summary", "Pomalá <b>mrtvola</b>."),
        ("now", ""),
        (
            "text",
            "# Mrtvola\r\n\r\n**Kouše**, viz [[guide:wolf|vlk]] a [[nikdo]].\n\n<script>x</script> [zlo](javascript:x)",
        ),
        ("stats", "hp: [15"),
    ]
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .into();
    let send = async |form: &HashMap<String, String>| {
        admin::handle(&ctx, "/edit/guide/zombie", &HashMap::new(), Some(form)).await
    };

    // A mistake keeps what was typed.
    let wrong = send(&form).await;
    assert!(wrong.status == 400 && wrong.body.contains("not valid YAML") && wrong.body.contains("**Kouše**"));
    form.insert("stats".into(), "hp: 15\nmax_hp: 15".into());

    // A preview shows the page and saves nothing.
    form.insert("action".into(), "preview".into());
    let preview = send(&form).await.body;
    assert!(
        preview.contains("<strong>Kouše</strong>") && preview.contains("lead nowhere: nikdo"),
        "{preview}"
    );
    assert!(!open("/page/guide/zombie").await.contains("Kouše"));

    // Someone else's change in between is not lost without a warning.
    form.insert("action".into(), "save".into());
    let good = form.insert("version".into(), "0".repeat(16)).unwrap();
    assert!(send(&form).await.body.contains("has changed since you opened it"));
    form.insert("version".into(), good);
    let saved = send(&form).await;
    assert_eq!(
        (saved.status, saved.location.as_deref()),
        (303, Some("/page/guide/zombie?saved=1"))
    );
    let page = open("/page/guide/zombie").await;
    for part in [
        "<h1>Mrtvola</h1>",
        "href=\"/page/guide/wolf\" title=\"guide:wolf\">vlk</a>",
        "class=missing title=\"There is no page nikdo\"",
        "&lt;script&gt;",
        "<del>",
    ] {
        assert!(page.contains(part), "{part} is missing in {page}");
    }
    for part in ["<b>mrtvola", "<script>", "href=\"javascript"] {
        assert!(!page.contains(part), "{part} is in {page}");
    }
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
        started.contains("Page: silent-mill/odo\n") && !started.contains("Not shown"),
        "{started}"
    );
    let own = t.ok("read_page", json!({"campaign": c, "pages": ["campaign"]})).await;
    assert!(
        own.contains("everyone reaches level 2") && own.contains("next_time"),
        "{own}"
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
            json!({"campaign": c, "title": "Session 1", "type": "session", "summary": "x", "text": "See [[hild]] and [[campaign]]."}),
        )
        .await;
    assert!(broken.contains("hild (did you mean silent-mill/hilde?)"), "{broken}");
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

#[tokio::test(flavor = "current_thread")]
async fn an_event_is_written_once_and_shows_everywhere() {
    let t = Table::new().await;
    let c = t.start().await;
    for title in ["Mira", "Baker", "Oven"] {
        let page = json!({"campaign": c, "title": title, "type": "npc", "summary": format!("{title} of the village.")});
        t.ok("write_page", page).await;
    }
    let read = |page: &str| json!({"campaign": c, "pages": [page]});
    let saved = t
        .ok(
            "save_event",
            json!({"campaign": c, "what": "Mira slíbila pekaři novou pec.", "involved": ["oven", "mira"],
            "changes": [{"page": "baker", "now": "Čeká na pec."}]}),
        )
        .await;
    assert!(saved.contains("baker, oven, mira"), "{saved}");
    for page in ["mira", "baker", "oven", "campaign"] {
        let shown = t.ok("read_page", read(page)).await;
        assert!(shown.contains("- Session 1: Mira slíbila"), "{shown}");
        assert!(!shown.contains("Linked from"), "{shown}");
    }
    assert!(t.ok("read_page", read("baker")).await.contains("Now: Čeká na pec."));
    let again = json!({"campaign": c, "what": "Pec stojí.", "involved": ["oven"], "changes": [{"page": "baker", "now": "Peče."}]});
    t.ok("save_event", again).await;
    let baker = t.ok("read_page", read("baker")).await;
    assert!(baker.contains("Now: Peče.") && !baker.contains("Čeká"), "{baker}");
    // The session's page collects its events, and later ones belong to the next session.
    let session = json!({"campaign": c, "title": "Session 1", "type": "session", "summary": "O peci."});
    t.ok("write_page", session).await;
    let after = json!({"campaign": c, "what": "Pec praskla.", "involved": ["oven"]});
    assert!(t.ok("save_event", after).await.contains("session 2"));
    let record = t.ok("read_page", read("session-1")).await;
    assert!(record.contains("Pec stojí") && !record.contains("praskla"), "{record}");
    // Events can be found, but do not crowd a plain list. What is wrong saves nothing.
    let find = |query: &str| json!({"campaign": c, "book": "campaign", "query": query});
    assert!(t.ok("search", find("prasklá")).await.contains("event-3"));
    assert!(t.ok("search", find("peče")).await.contains("baker |"));
    assert!(!t.ok("search", find("")).await.contains("event-"));
    let wrong =
        json!({"campaign": c, "what": "x", "involved": ["nobody"], "changes": [{"page": "baker", "now": "Pryč."}]});
    assert!(t.call("save_event", wrong).await.is_err());
    assert!(!t.ok("read_page", read("baker")).await.contains("Pryč"));
}

#[tokio::test(flavor = "current_thread")]
async fn story_maps_are_for_reference_and_live_maps_hold_everyone() {
    let t = Table::new().await;
    let started = t
        .ok(
            "start_campaign",
            json!({"title": "Hill", "summary": "Heroes.", "story": "stories:glass-barrow"}),
        )
        .await;
    let c = started.split("ID is ").nth(1).unwrap().split('.').next().unwrap();
    let found = t
        .ok(
            "search",
            json!({"campaign": c, "book": "campaign", "query": "halls", "limit": 50}),
        )
        .await;
    let story = "glass-barrow/barrow-halls";
    assert!(found.contains(story), "{found}");
    let seen = t.ok("view_map", json!({"campaign": c, "map": story})).await;
    assert!(seen.starts_with("Story map"), "{seen}");
    t.ok("copy_page", json!({"campaign": c, "from": "stories:heroes/tilly"}))
        .await;
    let edit = |map: &str, changes: Value| json!({"campaign": c, "map": map, "changes": changes});
    let place = json!([{"op": "place", "page": "tilly", "at": "B2"}]);
    assert!(
        t.call("edit_map", edit(story, place.clone()))
            .await
            .unwrap_err()
            .contains("story map")
    );
    let on = json!({"campaign": c, "from": "guide:rat", "map": story, "at": ["B2"]});
    assert!(t.call("copy_page", on).await.unwrap_err().contains("story map"));
    let whole = json!([{"op": "reveal", "source": story}]);
    assert!(
        t.call("edit_map", edit("halls", whole))
            .await
            .unwrap_err()
            .contains("comes into view")
    );
    let part = json!([{"op": "reveal", "source": story, "from": "A1", "to": "F6"}, {"op": "place", "page": "tilly", "at": "B2"}]);
    let live = t.ok("edit_map", edit("halls", part)).await;
    assert!(live.contains("Live map") && live.contains("1 = tilly at B2"), "{live}");
    // Going to another map takes them off the first.
    let tent = json!([{"op": "new", "width": 5, "height": 5}, {"op": "place", "page": "tilly", "at": "C3"}]);
    t.ok("edit_map", edit("tent", tent)).await;
    assert!(
        !t.ok("view_map", json!({"campaign": c, "map": "halls"}))
            .await
            .contains("tilly")
    );
    let set = json!({"campaign": c, "page": "tilly", "set": {"position.at": "A1"}});
    assert!(t.call("update_stats", set).await.unwrap_err().contains("edit_map"));
    t.ok(
        "write_page",
        json!({"campaign": c, "page": "tilly", "stats": {"hp": 3}}),
    )
    .await;
    assert!(
        t.ok("view_map", json!({"campaign": c, "map": "tent"}))
            .await
            .contains("tilly at C3")
    );
    t.ok("delete_page", json!({"campaign": c, "page": "tent"})).await;
    assert!(
        !t.ok("read_page", json!({"campaign": c, "pages": ["tilly"]}))
            .await
            .contains("position")
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_whole_turn_in_one_call() {
    let t = Table::new().await;
    let c = t.start().await;
    for hero in ["brannoc", "tilly", "ilse"] {
        t.ok(
            "copy_page",
            json!({"campaign": c, "from": format!("stories:heroes/{hero}")}),
        )
        .await;
    }
    let field = json!([{"op": "new", "width": 20, "height": 8}, {"op": "fill", "from": "A1", "to": "T8", "terrain": "."},
        {"op": "place", "page": "brannoc", "at": "A1"}, {"op": "place", "page": "tilly", "at": "A8"}]);
    t.ok("edit_map", json!({"campaign": c, "map": "field", "changes": field}))
        .await;
    let wolf = t
        .ok(
            "copy_page",
            json!({"campaign": c, "from": "guide:wolf", "set": {"hp": 1000, "ac": 30}, "map": "field", "at": ["F1"]}),
        )
        .await;
    assert!(wolf.contains("wolf (3) at F1"), "{wolf}");
    let act = |mut actions: Value, next: bool| {
        actions[0]["next_turn"] = next.into();
        json!({"campaign": c, "actions": actions})
    };
    let strike = json!([{"kind": "attack", "actor": "brannoc", "target": "wolf", "move_to": "E1", "reason": "x"}]);
    assert!(
        t.call("roll_action", act(strike.clone(), true))
            .await
            .unwrap_err()
            .contains("no fight")
    );
    t.ok(
        "fight",
        json!({"campaign": c, "action": "start", "who": ["brannoc", "wolf"]}),
    )
    .await;
    let done = t.ok("roll_action", act(strike, true)).await;
    assert!(
        done.contains("brannoc (1): A1 -> E1, 20 feet of 30.") && done.contains("It is the turn of"),
        "{done}"
    );
    // Against AC 30 only a natural 20 hits, and a miss still hurts.
    assert!(
        done.contains("Graze: 3 slashing damage") || done.contains("CRITICAL HIT"),
        "{done}"
    );
    assert!(done.contains("wolf hp: 1000 -> "), "{done}");
    let (a, b) = (done, t.ok("fight", json!({"campaign": c, "action": "next"})).await);
    let wolfs = if a.contains("the turn of Wolf") { &a } else { &b };
    assert!(wolfs.contains("Pack Tactics: The wolf has Advantage"), "{wolfs}");
    let turns = |s: &str| s.contains("Second Wind");
    let mut seen = vec![a, b];
    assert!(seen.iter().any(|s| turns(s)), "{seen:?}");
    t.ok(
        "update_stats",
        json!({"campaign": c, "page": "brannoc", "set": {"resources.second_wind": 0}}),
    )
    .await;
    seen = vec![];
    for _ in 0..2 {
        seen.push(t.ok("fight", json!({"campaign": c, "action": "next"})).await);
    }
    assert!(!seen.iter().any(|s| turns(s)), "{seen:?}");
    let run = json!([{"kind": "move", "actor": "tilly", "move_to": "T8", "reason": "x"}]);
    let run = t.ok("roll_action", act(run, false)).await;
    assert!(run.contains("Too far: 95 feet with a speed of 30"), "{run}");

    // Spells: slots, healing up to the maximum, waking up, conditions and concentration.
    let cast = |spell: &str, target: &str| {
        act(
            json!([{"kind": "spell", "actor": "sister-ilse", "spell": spell, "target": target, "reason": "x"}]),
            false,
        )
    };
    t.ok(
        "update_stats",
        json!({"campaign": c, "page": "brannoc", "set": {"hp": 0, "conditions": ["Unconscious"]}}),
    )
    .await;
    let healed = t.ok("roll_action", cast("cure-wounds", "brannoc")).await;
    assert!(
        healed.contains("slots_1: 2 -> 1") && healed.contains("brannoc hp: 0 -> "),
        "{healed}"
    );
    assert!(healed.contains("awake") && healed.contains("from 2d8+3"), "{healed}");
    let blessed = t.ok("roll_action", cast("bless", "brannoc")).await;
    assert!(blessed.contains("Sister Ilse concentrates on Bless"), "{blessed}");
    assert!(
        t.call("roll_action", cast("cure-wounds", "brannoc"))
            .await
            .unwrap_err()
            .contains("no level 1 spell slots")
    );
    let sheet = t.ok("read_page", json!({"campaign": c, "pages": ["brannoc"]})).await;
    assert!(!sheet.contains("Unconscious"), "{sheet}");
    let light = act(
        json!([{"kind": "spell", "actor": "sister-ilse", "spell": "guide:light", "reason": "x"}]),
        false,
    );
    assert!(t.ok("roll_action", light).await.contains("no roll needed"));
    // A failed save against Sleep is certain here.
    t.ok(
        "update_stats",
        json!({"campaign": c, "page": "sister-ilse", "set": {"spell_dc": 40, "resources.slots_1": 1}}),
    )
    .await;
    let slept = t.ok("roll_action", cast("sleep", "wolf")).await;
    assert!(
        slept.contains("wolf is incapacitated, saved.") && slept.contains("concentration on Bless ends"),
        "{slept}"
    );
    // Any trait that the DM makes up works like those in the books.
    let awake = json!({"campaign": c, "page": "wolf", "remove": {"conditions": "incapacitated"}});
    t.ok("update_stats", awake).await;
    let odd = json!({"name": "Bojí se zvonů", "note": "Když zazvoní zvon, uteče.", "when": "attack", "after": "roll"});
    t.ok(
        "update_stats",
        json!({"campaign": c, "page": "wolf", "add": {"traits": odd}}),
    )
    .await;
    let bite = json!([{"kind": "attack", "actor": "wolf", "target": "brannoc", "move_to": "F1", "reason": "x"}]);
    assert!(
        t.ok("roll_action", act(bite, false))
            .await
            .contains("Remember Bojí se zvonů")
    );
}

/// A stand-in for Jev that sends the same answer every time, or none at all.
fn stand_in(status: &'static str, body: &'static str) -> Jev {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            if status.is_empty() {
                std::thread::sleep(std::time::Duration::from_secs(5));
                continue;
            }
            let mut seen = String::new();
            let mut buffer = [0; 4096];
            while !seen.contains("\"model\"") {
                let n = stream.read(&mut buffer).unwrap();
                seen += &String::from_utf8_lossy(&buffer[..n]);
            }
            assert!(seen.contains("Bearer key-of-the-test"));
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all((head + body).as_bytes()).unwrap();
        }
    });
    Jev::new(&at, "key-of-the-test")
}

#[tokio::test(flavor = "current_thread")]
async fn saving_works_whatever_jev_says() {
    const YES: &str = r#"{"model": "jev-1", "answers": {"page_1": {"type": "noul", "noul": 0.93}}}"#;
    const NO: &str = r#"{"model": "jev-1", "answers": {"page_1": {"type": "noul", "noul": 0.04}}}"#;
    for (jev, warns, shown) in [
        (None, false, "not checked"),
        (
            Some(stand_in("200 OK", YES)),
            true,
            "Probability of a contradiction: 93 %",
        ),
        (Some(stand_in("200 OK", NO)), false, "no contradiction"),
        (Some(stand_in("401 Unauthorized", "{}")), false, "401"),
        (Some(stand_in("200 OK", "nonsense")), false, "not JSON"),
        (Some(stand_in("", "")), false, "timeout"),
    ] {
        let t = Table::with(jev).await;
        let c = t.start().await;
        let page = json!({"campaign": c, "title": "Odo", "type": "npc", "summary": "Living miller.", "now": "Dead."});
        let saved = t.ok("write_page", page).await;
        assert!(saved.starts_with("Created odo."), "{saved}");
        assert_eq!(saved.contains("may contradict"), warns, "{saved}");
        let page = admin::handle(&context(&t.0), &format!("/page/{c}/odo"), &HashMap::new(), None).await;
        assert!(page.body.contains(shown), "{shown}: {}", page.body);
        assert!(!page.body.contains("key-of-the-test"));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn the_migrations_alone_fill_the_books() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/migrations");
    let sql = std::fs::read_to_string(dir.join("0004_content.sql")).unwrap();
    // D1 takes statements of up to 100 kB.
    assert!(sql.split(";\n").all(|s| s.len() < 90_000));
    let file = std::env::temp_dir().join(format!("dm-migrations-{}.db", std::process::id()));
    let path = file.to_str().unwrap();
    drop(Sqlite::open(path).unwrap());
    rusqlite::Connection::open(path).unwrap().execute_batch(&sql).unwrap();
    let t = Table(Sqlite::open(path).unwrap());
    let found = t.ok("search", json!({"book": "guide", "query": "zombies"})).await;
    assert!(found.contains("guide:zombie |"), "{found}");
    let story = json!({"title": "Mill", "summary": "Two.", "story": "stories:silent-mill"});
    assert!(t.ok("start_campaign", story).await.contains("Page: silent-mill/odo"));
    drop(t);
    for end in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{path}{end}"));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_long_read_is_split_and_shows_each_event_once() {
    let t = Table::new().await;
    let started = t
        .ok(
            "start_campaign",
            json!({"title": "Mohyla", "summary": "Tři přátelé.", "story": "stories:glass-barrow", "reason": "start"}),
        )
        .await;
    let c = started.split("ID is ").nth(1).unwrap().split('.').next().unwrap();
    let who = json!(["glass-barrow/torra", "glass-barrow/nettle"]);
    t.ok(
        "save_event",
        json!({"campaign": c, "what": "Torra a Nettle vyrazily skleněné dveře.", "involved": who, "reason": "door"}),
    )
    .await;
    let both = t.ok("read_page", json!({"campaign": c, "pages": who})).await;
    assert_eq!(both.matches("vyrazily skleněné").count(), 1, "{both}");
    assert!(both.contains("1 more, already listed above"), "{both}");

    let all = t
        .ok("read_page", json!({"campaign": c, "pages": ["glass-barrow/*"]}))
        .await;
    assert!(all.len() < 45_000, "{}", all.len());
    let left = all
        .split("in another call: ")
        .nth(1)
        .expect("too long for one answer")
        .trim();
    let rest: Vec<&str> = left.split(", ").collect();
    let more = t.ok("read_page", json!({"campaign": c, "pages": rest})).await;
    assert!(more.contains(&format!("Page: {}\n", rest[0])), "{left}");
}

/// What would otherwise take one call after another, each of which the players wait for.
#[tokio::test(flavor = "current_thread")]
async fn several_turns_and_what_follows_in_one_call() {
    let t = Table::new().await;
    let c = t.start().await;
    for hero in ["brannoc", "ilse"] {
        let from = format!("stories:heroes/{hero}");
        t.ok("copy_page", json!({"campaign": c, "from": from})).await;
    }
    let field = json!([{"op": "new", "width": 12, "height": 8}, {"op": "fill", "from": "A1", "to": "L8", "terrain": "."},
        {"op": "place", "page": "brannoc", "at": "C3"}, {"op": "place", "page": "ilse", "at": "C5"}]);
    let made = json!({"campaign": c, "map": "field", "changes": field});
    assert!(
        t.call("edit_map", made.clone())
            .await
            .unwrap_err()
            .contains("sister-ilse")
    );
    let mut made = made;
    made["changes"][3]["page"] = "sister-ilse".into();
    t.ok("edit_map", made).await;
    let wolves = json!({"campaign": c, "from": "guide:wolf", "title": "Pack wolf", "count": 2, "set": {"ac": 1, "hp": 1},
        "map": "field", "at": ["D3", "D5"]});
    t.ok("copy_page", wolves).await;
    // The order is fixed: Brannoc, a wolf, Ilse, the other wolf.
    for (who, initiative) in [
        ("brannoc", 90),
        ("pack-wolf-1", 60),
        ("sister-ilse", 30),
        ("pack-wolf-2", 0),
    ] {
        let quick = json!({"campaign": c, "page": who, "set": {"initiative": initiative}});
        t.ok("update_stats", quick).await;
        let action = if who == "brannoc" { "start" } else { "join" };
        t.ok("fight", json!({"campaign": c, "action": action, "who": [who]}))
            .await;
    }

    // Brannoc strikes until the wolf is down, which then does not bite. AC 1 is hit by all but a natural 1.
    let turn = json!({"campaign": c, "actions": [
        {"kind": "attack", "actor": "brannoc", "target": "pack-wolf-1", "times": 10, "reason": "x", "next_turn": true,
         "changes": [{"add": {"resources.second_wind": -1, "conditions": "angry"}}]},
        {"kind": "attack", "actor": "pack-wolf-1", "target": "brannoc", "reason": "x", "next_turn": true},
        {"kind": "save", "actor": ["brannoc", "sister-ilse"], "ability": "dex", "dc": 40, "damage": "1d4 fire", "reason": "x",
         "if_fails": [{"add": {"conditions": "prone"}}, {"page": "pack-wolf-2", "move_to": "E5"}]},
        {"kind": "check", "actor": "brannoc", "ability": "str", "dc": -20, "reason": "x",
         "if_works": [{"set": {"key": "found"}}], "if_fails": [{"set": {"key": "lost"}}]}]});
    let done = t.ok("roll_action", turn).await;
    for part in [
        "resources.second_wind: 2 -> 1",
        "1. Pack wolf 1 is down and is not attacked again.\n",
        "pack-wolf-1 hp: 1 -> 0",
        "2. Pack wolf 1 is down and does nothing",
        "Brannoc: dex save",
        "Sister Ilse: conditions: [\"prone\"]",
        "pack-wolf-2 (4): D5 -> E5",
        "key: null -> \"found\"",
        "It is the turn of",
    ] {
        assert!(done.contains(part), "{part} is missing in {done}");
    }
    assert!(!done.contains("lost"), "{done}");
    assert_eq!(done.matches("not attacked again").count(), 1, "{done}");
    // Whoever follows the fallen wolf still has their turn.
    let after = t.ok("fight", json!({"campaign": c, "action": "show"})).await;
    assert!(after.contains("It is the turn of Sister Ilse"), "{after}");
    // One roll of the damage for everyone.
    let fire: Vec<&str> = done.split(" fire from 1d4: ").skip(1).map(|s| &s[..1]).collect();
    assert!(fire.len() == 2 && fire[0] == fire[1], "{done}");

    // Resistance while a condition lasts, and conditions that end by themselves.
    let rage = json!({"campaign": c, "page": "brannoc", "set": {"hp": 50, "max_hp": 50, "conditions": ["raging", "reckless until his next turn"]},
        "add": {"traits": {"name": "Rage", "effect": {"resist": "slashing, cold", "while": "raging"}}}});
    t.ok("update_stats", rage).await;
    let cold = json!({"campaign": c, "actions": [{"kind": "save", "actor": "brannoc", "ability": "dex", "dc": 40, "damage": "10 cold", "reason": "x"}]});
    let done = t.ok("roll_action", cold).await;
    assert!(
        done.contains("resistant, halved") && done.contains("hp: 50 -> 45"),
        "{done}"
    );
    let mut over = String::new();
    for _ in 0..5 {
        over += &t.ok("fight", json!({"campaign": c, "action": "next"})).await;
    }
    assert!(
        over.contains("Over for Brannoc: \"reckless until his next turn\"."),
        "{over}"
    );

    // Durations that end with a turn rather than before it, or with someone else's.
    let stay = json!({"campaign": c, "page": "brannoc", "set": {"hp": 1, "max_hp": 12,
        "conditions": ["stunned until the end of his next turn", "cursed until the end of Ilse's next turn"]}});
    t.ok("update_stats", stay).await;
    let pass = json!({"campaign": c, "actions": [{"kind": "other", "actor": "brannoc", "reason": "x", "next_turn": true,
        "changes": [{"add": {"hp": "1d4+20", "temp_hp": "1d4"}}]}]});
    let done = t.ok("roll_action", pass).await;
    assert!(
        done.contains("hp: 1 -> 12 (1d4+20 = ") && done.contains("temp_hp: 0 -> "),
        "{done}"
    );
    assert!(
        done.contains("Over for Brannoc: \"stunned until the end of his next turn\"."),
        "{done}"
    );
    assert!(!done.contains("Over for Brannoc: \"cursed"), "{done}");

    // One trait is replaced or removed by its name, and a reminder can wait for a number on the die.
    let odd = |note: &str, after: u8| json!({"campaign": c, "page": "brannoc", "add": {"traits": {"name": "Odd", "note": note, "after": after}}});
    t.ok("update_stats", odd("old", 1)).await;
    let done = t.ok("update_stats", odd("new", 7)).await;
    assert!(done.matches("Odd").count() == 1 && !done.contains("new"), "{done}");
    let look = json!({"campaign": c, "actions": [{"kind": "check", "actor": "brannoc", "ability": "wis", "dc": 10, "times": 10, "reason": "x"}]});
    let mut done = String::new();
    while !done.contains(", 7") {
        done = t.ok("roll_action", look.clone()).await;
        assert!(!done.contains("old"), "{done}");
        for line in done.lines().filter(|l| l.contains("against DC")) {
            assert_eq!(line.contains("Remember Odd: new"), line.contains(", 7"), "{line}");
        }
    }
    let gone = json!({"campaign": c, "page": "brannoc", "remove": {"traits": "odd"}});
    assert!(!t.ok("update_stats", gone).await.contains("Odd"));

    // A mistake in a later action, or in what follows, rolls nothing and saves nothing.
    let hp = async || t.ok("read_page", json!({"campaign": c, "pages": ["brannoc"]})).await;
    let before = hp().await;
    for wrong in [
        json!({"kind": "attack", "actor": "nobody", "target": "brannoc", "reason": "x"}),
        json!({"kind": "save", "actor": "brannoc", "ability": "dex", "dc": 5, "reason": "x",
            "if_works": [{"remove": {"conditions": "asleep"}}]}),
        json!({"kind": "save", "actor": "brannoc", "ability": "dex", "dc": 5, "reason": "x", "if_fails": [{"set": {"map": 1}}]}),
    ] {
        let hurt =
            json!({"kind": "save", "actor": "brannoc", "ability": "dex", "dc": 40, "damage": "1 cold", "reason": "x"});
        let both = json!({"campaign": c, "actions": [hurt, wrong]});
        let error = t.call("roll_action", both).await.unwrap_err();
        assert!(error.contains("action 2, so nothing was rolled"), "{error}");
    }
    assert_eq!(before, hp().await);

    // A dragon's breath is one action for everyone in it.
    let dragon = json!({"campaign": c, "from": "guide:young-red-dragon", "title": "Drak"});
    t.ok("copy_page", dragon).await;
    let breath = json!({"campaign": c, "actions": [{"kind": "attack", "actor": "drak", "attack": "fire breath",
        "target": ["brannoc", "sister-ilse"], "reason": "x"}]});
    let done = t.ok("roll_action", breath).await;
    assert!(
        done.contains("Brannoc against Drak: Fire Breath") && done.matches("16d6").count() == 2,
        "{done}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_game_opens_with_one_call() {
    let t = Table::new().await;
    let new = t.ok("open_game", json!({"language": "Czech"})).await;
    for part in [
        "# Dungeon Mastering",
        "# Playing in Czech",
        "no campaign to continue",
        "stories:silent-mill |",
    ] {
        assert!(new.contains(part), "{part} is missing in {new}");
    }
    let story = json!({"title": "Mohyla", "summary": "Tři.", "story": "stories:glass-barrow", "reason": "x"});
    let started = t.ok("start_campaign", story).await;
    let c = started
        .split("ID is ")
        .nth(1)
        .unwrap()
        .split('.')
        .next()
        .unwrap()
        .to_string();
    assert!(started.contains("# The Glass Barrow (story)") && started.contains("Not shown"));
    t.start().await;
    // The last part of a name is enough, also in links, and one call saves an event with everything it changed.
    let saved = t
        .ok(
            "save_event",
            json!({"campaign": c, "what": "Torra se pohádala s králem.", "involved": ["king-hareth"],
                "changes": [{"page": "torra", "now": "Hraje Kuba. Zlobí se na krále.", "add": {"hp": -3}}]}),
        )
        .await;
    assert!(
        saved.contains("glass-barrow/torra, glass-barrow/king-hareth") && saved.contains("Torra: hp: "),
        "{saved}"
    );
    t.ok(
        "write_page",
        json!({"campaign": c, "title": "Večer první", "type": "session", "summary": "První večer.", "text": "Potkali [[old-wren|Wren]]."}),
    )
    .await;
    let again = t.ok("open_game", json!({"campaign": c})).await;
    for part in [
        "Pass this ID to every call",
        "# Večer první",
        "[[glass-barrow/old-wren|Wren]]",
        "Torra se pohádala s králem.",
        "# King Hareth",
        "# Other campaigns",
    ] {
        assert!(again.contains(part), "{part} is missing in {again}");
    }
    let hero = |name: &str| again.contains(&format!("# {name} (character)"));
    assert!(hero("Torra") && !hero("Ghazra"), "only heroes in play");
    assert!(new.len() < 45_000 && again.len() < 45_000 && started.len() < 45_000);
}

/// A player who does not know the rules is asked before the turn goes on, until they have used the trait once.
#[tokio::test(flavor = "current_thread")]
async fn a_hit_stops_for_a_choice_the_player_does_not_know() {
    let t = Table::new().await;
    let c = t.start().await;
    t.ok(
        "copy_page",
        json!({"campaign": c, "from": "stories:glass-barrow/ghazra"}),
    )
    .await;
    let wolf = json!({"campaign": c, "from": "guide:wolf", "set": {"ac": 1, "hp": 500, "max_hp": 500}});
    t.ok("copy_page", wolf).await;
    for (who, initiative, action) in [("ghazra", 90, "start"), ("wolf", 0, "join")] {
        let first = json!({"campaign": c, "page": who, "set": {"initiative": initiative}});
        t.ok("update_stats", first).await;
        t.ok("fight", json!({"campaign": c, "action": action, "who": [who]}))
            .await;
    }
    let strike = |more: Value| {
        let mut hit =
            json!({"kind": "attack", "actor": "ghazra", "attack": "Longsword", "target": "wolf", "reason": "x"});
        hit.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let bite = json!({"kind": "save", "actor": "ghazra", "ability": "str", "dc": 1, "reason": "after"});
        json!({"campaign": c, "actions": [hit, bite]})
    };
    let turn = async || t.ok("fight", json!({"campaign": c, "action": "show"})).await;
    // Ten tries: one natural 1 after another is out of the question.
    let done = t
        .ok("roll_action", strike(json!({"times": 10, "next_turn": true})))
        .await;
    assert!(
        done.contains("Stopped after this hit")
            && done.contains("The player of Ghazra")
            && done.contains("action 1, 2."),
        "{done}"
    );
    assert!(
        !done.contains("str save") && !done.contains("Remember Divine Smite"),
        "{done}"
    );
    assert!(turn().await.contains("It is the turn of Ghazra"));

    // No offer if they do not want it, for a javelin, or when nothing is left to pay with.
    let goes_on = async |more: Value| {
        let done = t.ok("roll_action", strike(more)).await;
        assert!(done.contains("str save") && !done.contains("Stopped"), "{done}");
    };
    goes_on(json!({"times": 10, "use": "none"})).await;
    goes_on(json!({"times": 10, "attack": "Javelin", "distance": 20})).await;
    let pay =
        |n: i64| json!({"campaign": c, "page": "ghazra", "set": {"resources.free_smite": n, "resources.slots_1": 0}});
    t.ok("update_stats", pay(0)).await;
    goes_on(json!({"times": 10})).await;
    t.ok("update_stats", pay(1)).await;

    let smite = |name: &str| {
        json!({"campaign": c, "actions": [{"kind": "other", "actor": "ghazra", "use": name, "reason": "x", "next_turn": true,
            "changes": [{"add": {"resources.free_smite": -1}}, {"page": "wolf", "set": {"hp": 1}}, {"page": "wolf", "add": {"hp": "-2d8"}}]}]})
    };
    let wrong = t.call("roll_action", smite("Divine Smile")).await.unwrap_err();
    assert!(
        wrong.contains("has no trait") && wrong.contains("Divine Smite"),
        "{wrong}"
    );
    let done = t.ok("roll_action", smite("divine smite")).await;
    assert!(done.contains("hp: 1 -> 0 (-2d8 = "), "{done}");

    // Known by now, so the turn goes on with only a reminder.
    t.ok("update_stats", pay(1)).await;
    t.ok(
        "update_stats",
        json!({"campaign": c, "page": "wolf", "set": {"hp": 500}}),
    )
    .await;
    let done = t.ok("roll_action", strike(json!({"times": 10}))).await;
    assert!(
        done.contains("str save") && done.contains("Remember Divine Smite") && !done.contains("Stopped"),
        "{done}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn admins_manage_who_may_come_in() {
    let t = Table::new().await;
    let db = &t.0;
    let role = async |email: &str| users::find(db, email).await.unwrap().map(|u| u.role);
    // The migration adds the first user, and the server its own.
    assert_eq!(role("sedlak@flih.cz").await, Some(Role::Admin));
    assert_eq!(role(DEV_USER).await, Some(Role::Admin));
    assert_eq!(role("pavla@example.com").await, None);
    assert_eq!(role("").await, None);

    let ctx = context(db);
    let send = async |action: &str, email: &str, role: &str| {
        let form = [("action", action), ("email", email), ("role", role)].map(|(k, v)| (k.to_string(), v.to_string()));
        admin::handle(&ctx, "/users", &HashMap::new(), Some(&form.into())).await
    };
    let added = send("set", " Pavla@Example.com ", "player").await;
    assert_eq!((added.status, added.location.as_deref()), (303, Some("/users")));
    assert_eq!(role("PAVLA@example.com").await, Some(Role::Player));
    assert_eq!(send("set", "pavla@example.com", "admin").await.status, 303);
    assert_eq!(role("pavla@example.com").await, Some(Role::Admin));
    for (action, email, role, why) in [
        ("set", "pavla", "player", "not an e-mail"),
        ("set", "pavla@example.com", "owner", "no such role"),
        ("remove", "nobody@example.com", "", "no such user"),
        ("remove", DEV_USER, "", "yourself"),
        ("set", DEV_USER, "player", "yourself"),
    ] {
        let refused = send(action, email, role).await;
        assert!(
            refused.status == 400 && refused.body.contains(why),
            "{why}: {}",
            refused.body
        );
    }
    assert_eq!(send("remove", "pavla@example.com", "").await.status, 303);
    assert_eq!(role("pavla@example.com").await, None);
    assert_eq!(role(DEV_USER).await, Some(Role::Admin));
    let page = admin::handle(&ctx, "/users", &HashMap::new(), None).await.body;
    assert!(
        page.contains("role player → admin")
            && page.contains("History <small>3</small>")
            && page.contains(&format!("· {DEV_USER}")),
        "{page}"
    );

    let player = dm_server::context(db, "x@example.com", Role::Player);
    assert!(users::set(&player, "x@example.com", "admin").await.is_err());
    assert!(users::set(&player, "y@example.com", "admin").await.is_err());
    assert!(users::remove(&player, DEV_USER).await.is_err());
}

#[tokio::test(flavor = "current_thread")]
async fn the_logs_name_who_did_it() {
    const YES: &str = r#"{"model": "jev-1", "answers": {"page_1": {"type": "noul", "noul": 0.93}}}"#;
    let t = Table::with(Some(stand_in("200 OK", YES))).await;
    let c = t.start().await;
    let odo = json!({"campaign": c, "title": "Odo", "type": "npc", "summary": "Living miller."});
    t.ok("write_page", odo).await;
    let mut ctx = context(&t.0);
    ctx.user.email = "editor@example.com".into();
    let path = format!("/edit/{c}/odo");
    let editor = admin::handle(&ctx, &path, &HashMap::new(), None).await.body;
    let version = editor.split("name=version value=\"").nth(1).unwrap()[..16].to_string();
    let form = [
        ("title", "Odo"),
        ("type", "npc"),
        ("summary", "Living miller."),
        ("now", "Dead."),
        ("text", ""),
        ("stats", ""),
        ("version", &version),
    ]
    .map(|(k, v)| (k.to_string(), v.to_string()));
    let saved = admin::handle(&ctx, &path, &HashMap::new(), Some(&form.into())).await;
    assert_eq!(
        (saved.status, saved.location),
        (303, Some(format!("/page/{c}/odo?saved=doubtful")))
    );
    let page = admin::handle(&ctx, &format!("/page/{c}/odo"), &HashMap::new(), None)
        .await
        .body;
    assert!(
        page.contains("· editor@example.com · <b class=bad>⚠ may contradict"),
        "{page}"
    );
    assert!(page.contains(&format!("call 2</a> · {DEV_USER}")), "{page}");
    let rows = |table: &str| {
        stmt(
            &format!("SELECT DISTINCT user FROM {table} WHERE user IS NOT NULL ORDER BY 1"),
            vec![],
        )
    };
    assert_eq!(t.0.query(rows("call_log")).await.unwrap().len(), 1);
    assert_eq!(t.0.query(rows("wiki_log")).await.unwrap().len(), 2);

    // The same answer among all checks.
    let checks = async |only: &str| {
        let q = [("only".to_string(), only.to_string())].into();
        admin::handle(&ctx, "/checks", &q, None).await.body
    };
    let all = checks("").await;
    assert!(
        all.contains("has a key") && all.contains("Zlý mlýn") && all.contains("93 %"),
        "{all}"
    );
    assert!(checks("warning").await.contains("93 %"));
    assert!(checks("fine").await.contains("Nothing here yet"));
}
