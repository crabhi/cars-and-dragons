# Agent dungeon master: requirements and decisions

Dec 31, 2026

This is the plan as agreed on that date. The living version is the shared design document; the playtest reports in `playtest/reports` propose changes to it.

## Goal and scope

We are building an MCP server that lets Claude, or another agent, run a D&D campaign as a standalone dungeon master (DM). It works like a virtual tabletop designed for an agent first. This is a fresh start that replaces the repository’s current approach and tackles fewer problems at a time.

- **Players:** several people sharing one device and one conversation with the agent, taking turns.
- **Audience:** first-time players are the main target. Harder stories serve experienced groups.
- **Format:** mostly one-evening adventures, plus two or three stories that span several sessions. Every campaign can be resumed, including the one-evening ones.
- **What fun depends on:** the DM adapts the story easily when players make bad decisions or miss the intended path.

## Design principles

The tools support the DM without tying its hands.

1. **State and rules are independent.** State tools write whatever the DM wants, with no rules validation. Rules tools evaluate and advise, and never change state.
2. **Rules tools can read state.** The DM can evaluate a real or hypothetical scenario before putting players through it, then decide what to write.
3. **The dice are honest.** The server makes every roll, and the dungeon master skill says the DM is bound by the result.
4. **The unseen world is fluid.** The DM may change anything players have not seen yet, such as removing a trap or adding monsters around the corner.
5. **The agent looks things up as needed.** Tools are small and independent, and no single call delivers a full briefing. The DM usually starts with its own notes.
6. **The server prescribes no workflows.** For example, the DM and player decide how a character gets created. The server only offers tools to write the sheet, look up rules and roll.

## Product decisions

### Dungeon master skill

- The MCP server comes with a skill that teaches an agent to be the DM. Connecting the server is what turns a generic agent into a dungeon master.
- The skill carries the DM’s instructions, such as being bound by the dice and starting from its own notes.
- Playtesting tunes the skill.

* The server’s own instructions stay short. They tell the agent that it is a dungeon master, what that means, and how to look up rules, tools and guidance.
* The detailed guidance is in the DM guide book, which the agent looks up when needed, so it works in agents without skill support and doesn’t fill every session’s context.

- We do not also publish the guidance as a native MCP skill.

### Maps

- There are two levels: a **world map** and a **location map**.
- Location maps use a grid, like a tabletop map with figures for the characters.
- A story’s **prepared map** is static reference, like a map printed in an adventure book. It does not change during play.
- The **live map** is built during play. The DM places things on it when a player can see them, so it doubles as the record of what players have seen.
- Unseen things, such as a monster sneaking up, stay off the live map until someone spots them.

### Wiki books

To the DM, the wiki is a small set of books. Pages can link across books, and every search names the book it looks in. The same tools work on all of them. We will playtest this model.

| Book | What it holds |
| --- | --- |
| DM guide | How to be a good dungeon master: mostly one page, with specific details looked up later. Also the rules reference, including monsters, spells and items |
| Stories | The library of ready-made stories |
| Campaign notes | The DM’s wiki notes for the current campaign |

Search returns a short summary of each matching page, not the full text. The DM then opens only the pages it needs. A search for “goblin” can show both the goblin’s stats and advice on running goblins, so the DM discovers guidance it did not know existed.

Every page must have a summary of one or two sentences, written by whoever writes the page. This includes the DM’s own notes. A page cannot be saved without one.

During play, the DM can write only to the campaign notes. The DM guide and stories are read-only for it, and an admin can edit them in the debug UI.

When we add separate players and accounts, access can be set by book: some visible only to certain people, others read-only.

The wiki holds structured data as well as text, for example monsters, items and maps. Search covers both, and pages can link to structured entries.

- Each campaign’s notes are free-form pages, organised by the agent.
- Campaign notes hold prepared locations, traps, secrets and plans.

### Czech content

- All text tools must support Czech, because many campaigns will be in Czech. This covers titles, page IDs, text and search.
- Search finds words typed without diacritics and in other inflected forms, so "goblina" finds "goblin".
- The rules reference stays in English. The DM looks rules up by their English terms and narrates in the players' language.

### Characters

- Characters are created in the agent conversation.
- A player can give a rough description and let the agent decide the details, or go through full character creation.

### Rules reference

- We bundle the latest System Reference Document, [SRD 5.2.1](https://media.dndbeyond.com/compendium-images/srd/5.2/SRD_CC_v5.2.1.pdf), with as many rules, monsters and other reference entries as possible.
- The rules reference is part of the DM guide book.
- The MCP server is the authoritative answer to any rules question.
- We add our own rules where something is unclear. They may live in separate files, but the MCP server presents them as part of one ruleset.
- The SRD’s Creative Commons attribution, and the note that we made changes, go in a file in the repository.

### Stories

- The server stores a library of stories so a session can start without much invention.
- The DM can write new stories, as a separate activity from playing a session.
- Stories ship with maps and ready-made characters, at different difficulty levels.
- A campaign may branch far from the story it started with.

### Tracked objects and notes

- Every object the server tracks has its own identity. Each one is a wiki page with free-form text and stats, so two goblins in the same fight are two pages.
- Current hit points are part of the stats on the object’s page. The live map holds the object’s position and links to its page.
- Free-form notes can be attached to basically anything, because the page’s text is where they go.

* When a goblin enters play, its stats are copied from the reference goblin, with a link back. Later edits to the reference do not affect a running campaign.

### Secrets between players

- When only one player should know something, the DM tells that player privately and the group passes the device around.

### History and admin views

- One wiki log records every change, both text and stats. A campaign’s history is the subset of that log covering its pages. It is for inspection only at first.
- Dice rolls, rules evaluations and all lookups are logged separately from wiki edits, and each entry is tied to a campaign.
- All MCP tool calls made from a campaign share one sequence number, so reads, rolls and edits appear in the order they happened.
- The log is enough to show a page as it was at an earlier point, so we store no snapshots.
- The debug tools combine these logs with the wiki log into one view.
- Admin and debug views are web pages. They cover location maps, world maps, DM notes and anything else that helps explain the DM’s decisions.
- The tool developer gets admin access, which is a separate role from players.
- An admin can edit the DM guide and stories in the debug UI.
- The admin map shows everything the DM has placed.

## Tool list (draft)

This first draft has 13 tools. Names and boundaries are proposals for playtesting to refine. Every call made during play names its campaign.

| Group | Tool | What it does | Changes state |
| --- | --- | --- | --- |
| Campaigns | `list_campaigns` | Lists campaigns that can be started or resumed | No |
| Campaigns | `start_campaign` | Creates a campaign, from a story or empty | Yes |
| Books | `search` | Searches one named book and returns page summaries and types, with optional filters on type and stats | No |
| Books | `read_page` | Returns a page’s text, stats and links | No |
| Books | `write_page` | Creates or rewrites a page, with its required summary | Yes |
| Books | `update_stats` | Changes individual stats, such as current hit points | Yes |
| Books | `copy_page` | Copies a page into the campaign with a link back, such as a reference goblin entering play | Yes |
| Books | `delete_page` | Removes a page from view; the log keeps its content | Yes |
| Maps | `view_map` | Returns a prepared map, live location map or world map | No |
| Maps | `edit_map` | Applies a list of changes to a live map in one call: create it, change terrain, walls, places or routes, and place, move or remove objects | Yes |
| Maps | `measure` | Works out distance, movement range and line of sight | No |
| Dice and rules | `roll` | Rolls dice and returns the result, which binds the DM | No |
| Dice and rules | `evaluate_action` | Applies the rules to an attack, check, save or spell, using current or hypothetical stats | No |

Characters, monsters, items and notes have no tools of their own, because each one is a page. An initiative tracker is left out until playtests show whether the DM needs one.

### How the campaign is tracked

- `start_campaign` returns a campaign ID. To resume, the DM calls `list_campaigns`, which returns each campaign’s ID, name, summary and when it was last played.
- The DM passes the ID to every tool call during play. The server keeps no hidden “current campaign”.
- IDs are short and made of words, such as `amber-fox-lantern`, so they are easy to copy correctly.
- An unknown ID is rejected with an error that lists the closest matches. The server never guesses.
- The server checks that the campaign belongs to the logged-in account.

### How evaluating an action works

The evaluation tool is a deterministic calculator: the same inputs always give the same answer. It reads stats from pages, never rolls dice and never changes state.

**`evaluate_action`** takes the kind of action, who acts, who or what it targets, and any what-if changes, such as advantage or a different armour class. It returns what to roll, the chance of success, the effect on success and the rules it used. It also says what it could not account for.

Example: a goblin with +4 to hit attacks a character with armour class 15.

1. The DM calls `evaluate_action`. It answers: roll 1d20+4 against 15, a 50% chance to hit, and 1d6+2 damage on a hit.
2. The DM decides whether to go ahead. If so, it calls `roll`, and that result is binding.
3. On a hit, the DM calls `roll` for the damage, then `update_stats` to lower the character’s hit points.

The tool covers attacks, ability checks and saving throws. For spells it works out only the attack or save and the damage, and links to the spell’s page for everything else.

## Architecture

The server is a portable Rust application, and Cloudflare Workers is one of the places it runs.

| Area | Decision | Status |
| --- | --- | --- |
| Language | Rust, compiled to WebAssembly for Cloudflare | Decided |
| Local use | Standalone server with all features, for testing and local play | Decided |
| Hosting | Cloudflare Workers, behind a login | Decided |
| Portability | Storage and login sit behind small interfaces | Decided |
| Login | Google only, starting with a private OAuth app in testing mode | Decided |
| Storage | One SQL database for everything: D1 on Cloudflare, and plain SQLite in the standalone server | Decided |
| Campaign scope | Every object that belongs to a campaign stores a reference to it, and searches use it by default | Decided |
| History | One wiki log of all changes, with each campaign’s history as a subset. Rolls, rules evaluations and lookups are logged separately, per campaign | Decided |

The books are how the DM sees the data, and the single database is how we store it. A search of the campaign notes returns only the current campaign’s objects. That filter belongs in the storage layer, so individual tools cannot forget it. The campaign reference also leaves room to split storage by campaign later.

**Note for implementing agents:** these choices are open to challenge. You are free to propose anything we missed when designing the tools. If a choice such as the storage or the implementation language turns out to be wrong, suggest a different one, backed by data on where it hurt us during implementation.

References: [Wrangler](https://developers.cloudflare.com/workers/wrangler/), [local development](https://developers.cloudflare.com/workers/local-development/), [D1](https://developers.cloudflare.com/d1/), [workers-rs](https://github.com/cloudflare/workers-rs).

## Simulated playtests

Playtests have three jobs: tune the dungeon master skill, settle design questions with evidence, and produce the starter story library.

**Main measure:** can the DM easily change the course of the story when players make bad decisions or do not see the intended path?

| Question to settle | How we decide |
| --- | --- |
| Should the DM record a short rationale with its tool calls? | Keep it if it doesn’t ruin the experience or cost too much |
| Should the server track initiative and turns? | Whichever works best for the DM |
| How much should the rules tools do? | Start from advisory tools and adjust to what playtests show |

**Output:** a tuned dungeon master skill, and a set of stories with maps and characters at different difficulty levels. Beginner stories come alongside ones with trickier puzzles and tougher combat.

### Setup

- **Dungeon master:** one agent, using only our MCP server and its instructions, so we test what a real user would get.
- **Players:** two to four agents, each playing one character. They see only what the DM tells them.
- **Personas:** each player agent has one, such as a confused beginner, someone who wanders off, someone who picks bad fights, or an experienced tactician.
- **Reviewer:** a separate agent reads the transcript and logs, then scores the session.
- **Comparisons:** each design question runs the same story and personas with one thing changed. Runs are repeated, because single sessions vary a lot.
- **Human check:** the project owner plays a session or reads some transcripts before we trust the scores, because simulated players cannot really tell us whether a game is fun.

* **Models:** Opus is the dungeon master, Sonnet plays the characters and Fable is the reviewer.
* **Running the DM:** where possible, the DM runs through the `claude` command line with a local instance of the MCP server connected, as a human developer would run it.

### Scoring

| What we score | How |
| --- | --- |
| The DM adapts the story to what players do | Reviewer |
| The DM respects the dice | Reviewer, checked against the roll log |
| Rules are applied correctly | Reviewer, checked against the DM guide |
| Players have fun | Reviewer, plus the human check |
| Cost and number of tool calls | Measured directly |

### Finding missing tools

Playtests should suggest new tools that streamline the DM’s work, in the way `evaluate_action` does. The reviewer looks through the DM’s reasoning logs from the sessions for:

- calculations or lookups the DM repeats by hand
- sequences of tool calls that always go together
- mistakes and lost track of state that a tool would prevent

Each suggestion names the tool, shows the log excerpts behind it and says how often the problem came up. A comparison run then shows whether the tool helps.

**Note for playtesting agents:** you are free to propose tools or changes we missed. If a requirement turns out to make the game harder to play, ask the project owner whether to change it, and show what happened in the playtests.

## Deferred

These are out of the first version:

- Player view of the map, with unseen areas hidden
- Forking a campaign from an earlier point
- Multiplayer over the internet
- Tracking elapsed time to help the DM pace an evening
- Tools for human dungeon masters

## Open questions

- **Tool list:** the draft is agreed for the first version. Which missing or unnecessary parts do implementation and playtesting reveal?
- **Playtest setup:** how many runs does each comparison need?
