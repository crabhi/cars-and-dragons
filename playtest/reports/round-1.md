# Agent dungeon master: first playtests and suggestions

31 December 2026

The first version works: three campaigns, one of them in Czech, were played from start to finish without a failed tool call, and the simulated players rated their fun 4.5 to 4.95 out of 5. The weak spots were consistent. Fights lacked structure, notes went stale, the “hard” story was too easy, and the rules advice tool was never used.

## Stories and sessions

Opus ran the game through the real MCP server, Sonnet played each player separately, and Fable reviewed the transcripts and tool logs. A round is one message from every player and one answer from the dungeon master (DM).

|  | The Silent Mill | Vlčí zima | The Glass Barrow |
| --- | --- | --- | --- |
| Table | 2 beginners, English | 3 players, Czech | 3 tacticians, English |
| Story level | Easy, level 1 | Medium, level 2 | Hard, level 3 |
| Played | 2 sessions, 24 rounds | 1 session, 20 rounds | 1 session, 20 rounds |
| Players’ fun (of 5) | 4.8 | 4.5 | 4.95 |
| Reviewer: adaptation | 4 | 4 | 4 |
| Reviewer: dice honesty | 3 | 4 | 4 |
| Reviewer: rules | 3 | 3 | 3 |
| Reviewer: fun | 5 | 4 | 4 |
| Reviewer: memory | 3 | 4 | 3 |
| Reviewer: language | 5 | 4 | 5 |
| DM time per round | 16 s | 21 s | 25 s |
| Cost, DM only / whole run | $1.75 / $3.77 | $2.30 / $4.88 | $2.46 / $5.31 |

### The Silent Mill: Nora and Tom

**Story.** The mill has stopped, a boy is missing and the village blames goblins. Tilly, a burglar with a pet mouse, and Big Brannoc, whose sword is “mostly for pie”, find the boy safe with very polite goblins. His father had sold the bell that kept the drowned asleep.

- **Session 1 (16 rounds).** They calmed the mob with one question and followed clues from the bakery. They made peace with the goblins over a pie. Brannoc held two dead villagers’ attention from a rock in the river with a song about gravy, while Tilly fetched the bell. Nobody was hurt. The last scene was narrated rather than played, because Tom had said they had ten minutes left.
- **Session 2 (8 rounds).** The DM resumed from its notes alone, in a fresh conversation. The players picked a loose end, a warning scratched in the shrine, and the DM built a new mystery from it: a frightened mill hand, a man in grey gloves and three bells. It ended on a cliffhanger.

Full details: [story](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mill-beginners-20261231-120025/story.md) · [transcript with tool calls](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mill-beginners-20261231-120025/transcript.md)

### Vlčí zima: Jana, Petr and Lucie

**Story.** Wolves circle a snowbound village whose mayor let carters freeze outside the gate and kept their grain. The wolves turn out to be guarding the dead and the one survivor.

- **Session 1 (20 rounds, the whole story).** Petr’s charge at the wolf revealed the ravine she was keeping them from. The mayor confessed under pressure. A headbutt exposed a stolen purse and started a two-round tavern fight, which Ilse’s words helped to end. The players caught the villain early, so the DM invented his partner to keep the final scene dangerous. Nobody died, and the grain went back. All three players asked for a sequel.

Full details: [story](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/zima-czech-20261231-120025/story.md) · [transcript with tool calls](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/zima-czech-20261231-120025/transcript.md)

### The Glass Barrow: Mags, Dev and Oskar

**Story.** A burial hill turns to glass overnight, and a dead king inside asks who will sit on his throne next. A reeve, a prior and a mercenary captain each want a different answer.

- **Session 1 (20 rounds, the whole story).** The heroes got a ghost to confess after one round of fighting. They entered the hill as guests and proposed a rota of sitters, which the king accepted. They then won over every faction. The king ate bread under the stars and turned to dust at sunrise. The story was meant to last two or three sessions, and all three players said they had wanted another real fight.

Full details: [story](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/barrow-tactics-20261231-120025/story.md) · [transcript with tool calls](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/barrow-tactics-20261231-120025/transcript.md)

## Architecture and implementation

The planned architecture held up, so I suggest keeping it and spending the next round on fights and notes.

### What exists

- **`crates/core`** holds all 13 tools, dice, maps, search, Czech word handling and the debug pages. It does no input or output of its own.
- **`crates/server`** runs the core on your computer with an SQLite file. It accepts only local connections.
- **`crates/worker`** runs the same core on Cloudflare’s local emulator with D1. The database setup, Czech search, rolls and maps worked unchanged, at 12–21 ms per call. It has no login and must not be deployed yet.
- **`content/`** holds the DM guide, about 1,400 rules pages and three stories, one readable Markdown file per page.
- **`playtest/`** holds the harness, the three scenarios and the results. `flake.nix` creates the development environment.

### Suggestions

1. **Keep fight state in the database, not in prose.** Turn order, round and conditions lived in the DM’s head or in notes. In Vlčí zima, Brannoc acted before Ilse, who had won initiative. I would store the order with the live map.
2. **Let the server notice stale notes.** 19 of the 32 pages copied into campaigns were never updated afterwards. After the first Silent Mill session, the miller’s page still called him “drunk, ashamed and lying”. When a session page is saved, the server can list the linked pages that have not changed since they were copied.
3. **Write “what if the players win early” into every story.** Two of three groups got ahead of the story, and the DM had to invent the opposition.
4. **Compare before tuning.** The harness can already switch settings between runs. Before we rely on a tool change, I would play the same scenario several times with and without it.
5. **Cloudflare next steps.** Google login comes first, then loading the 1,400 pages into D1 and a test on the real service. None of these has been tried.
6. **Add transcripts to the debug pages.** They show calls and note changes, but not what was said at the table, so reviewing a session means switching between two places.

## Requirements

### Suggested changes

1. **Every fight starts with initiative, and turns resolve one at a time.** All three runs broke this. In The Glass Barrow the DM promised it away: “if you go, you go first.” In Vlčí zima it rolled two heroes’ actions together, although the first could have changed the second.
2. **The DM never plays a hero’s decisive moment.** “Tilly reaches up and hangs the bell” ended the first session without Nora choosing it. When time is short, the DM should cut travel and ask each player for one last action.
3. **“Hard” must cost something.** When an opponent’s condition for changing sides is met, they should still ask a price or act once more. If the group asked for fights, the DM should offer one.
4. **Beginners hear who they are.** Nora asked in the last round: “what’s a halfling, is that me? Have I been small this whole time?” Each ready-made hero needs a short “tell the player” line.
5. **Ending a session has a checklist.** It covers refreshing changed pages, items, gold and summaries, and settling whether the heroes gain a level. The beginners earned level 2 and were never told.
6. **The DM checks rules that players quote.** Mags said that being hit keeps a rage going. The rules say otherwise, and nobody corrected it.

### The questions we left open

- **Is the reason field useful?** Yes for reviewing. The DM filled it in on all 220 calls inside campaigns, with about 45 characters each. It rarely shows real deliberation. The stakes written before each roll and the interview after each session told us more. I would keep it for playtests and leave it off in normal play.
- **Do we need an initiative tracker?** I think yes. Two DMs asked for one in their interviews, and all three runs had turn order problems.
- **How much should the rules tools do?** Advice alone does not get used. `evaluate_action` and `measure` were called 0 times, against 57 rolls. The advice has to come with a call the DM makes anyway.
- **Does Czech work?** Yes. The reviewer called it natural and idiomatic. It noted a few untranslated names, such as “Sneak Attack”. Please read a few pages yourself, because no person has checked it.

## Tool shape

Two changes matter most: a fight tool, and rolls that read their bonuses from the page. The other changes make existing calls shorter.

The DM made 286 calls, and 127 of them directly followed a call to the same tool. It usually sent such calls together, 286 calls in 103 steps, so merging them saves reading and clutter more than waiting time.

| Tool | Calls | Right after the same tool |
| --- | --- | --- |
| `read_page` | 73 | 54 |
| `write_page` | 70 | 15 |
| `roll` | 57 | 33 |
| `update_stats` | 31 | 11 |
| `copy_page` | 26 | 13 |
| All others | 29 | 1 |

### New tools

1. **A fight tool.** It would roll initiative for a list of pages, keep the order, say whose turn it is and clean up at the end.
   - Seen in: 3 fights, with 16 separate initiative rolls (Vlčí zima calls 23–28 and 61–66, The Glass Barrow calls 16–19).
   - DM: “Add a fight tool that rolls initiative for a list, keeps the order and applies damage.”
2. **Resume a campaign in one call.** It would return the last session page, the heroes and one line about every other page.
   - Seen in: the only resumed session, which took 13 calls before the first word to the players.
   - DM: “One ‘resume campaign’ call could return the last session, the characters and linked pages.”

### Changes to existing tools

1. **`roll` takes who is acting and against whom.** It would read the bonus, Armor Class, cover and conditions from the pages and explain them, then roll. This would fold `evaluate_action` into the call the DM already makes. A hit could also apply its damage.
   - Seen in: every fight. One sword hit by Brannoc took 4 calls (Vlčí zima calls 40–43).
2. **`roll` accepts several rolls at once**, such as the same saving throw for a group.
   - Seen in: 33 repeated rolls. The two drowned villagers each saved separately, twice.
3. **`copy_page` answers in one line** and accepts stat changes and a map square.
   - Seen in: 26 copies returning 31,000 characters. All three DMs complained about it.
4. **`read_page` accepts several pages**, or a whole story.
   - Seen in: every new campaign. The Glass Barrow began with 17 reads in a row.
5. **`edit_map` returns only what changed** and keeps object numbers stable.
   - Seen in: Vlčí zima, where moving one token reprinted the whole map and the wolf changed from number 4 to 3.
6. **`update_stats` can add or remove one list item.**
   - Seen in: 6 of 9 stat updates in The Silent Mill, each resending a hero’s whole list of extra items to change one, often a pie.
7. **A broken link suggests the nearest page.**
   - Seen in: 10 warnings about `deed`, while `the-deed-of-the-seat` existed.
8. **`search` prefers the campaign’s own story** once a game is running.
   - Seen in: once. A Silent Mill search returned pages from The Glass Barrow, which could also spoil that story.

### From your notes

**Map pictures for players.** The debug pages now draw maps as pictures. An MCP tool can return the same picture. I have not checked which Claude apps would show it to the players, so I suggest a small trial first.

## Limits and next decisions

### What this round cannot tell

- Each scenario was played once, so differences between the runs may be chance.
- Players and reviewer are models. Simulated players are generous with fun scores, and real people will stray further.
- There were only a few rounds of fighting in total, so the combat rules are barely tested.
- Claude Code does not expose the DM’s private reasoning. I used its reason field, its text between calls and an interview after each session instead.
- The first Silent Mill session is the only one that was continued, so long campaigns are untested.

### Decisions for our review

1. Build the fight tool and the `roll` change first? I recommend both, followed by a second round with a scenario that has to be fought.
2. Fold `evaluate_action` into `roll` and drop it as a separate tool? I recommend it, because nobody called it.
3. Is about $5 per run acceptable for repeated comparisons? Three runs of one scenario with and without a change would cost about $25–30.
