# Agent dungeon master: third playtests and suggestions

2026-12-31

A long campaign works. The dungeon master (DM) ran five sessions in Czech, played by voice, to a real ending, and the players’ fun rose towards the end. Two things still need work: the DM talks too long for a voice game, and players wait too long while it saves notes and works out fights by hand.

This report covers round 3. The [report of round 2](round-2.md) is next to it.

## Stories and sessions

As before, Opus ran the game, Sonnet played each player and Fable reviewed. I played one long campaign, as planned. The DM started no background agents in it, so I corrected the guide and added a short second game to try them.

|  | The Glass Barrow | The Honey Fair |
| --- | --- | --- |
| Table | 3 friends, Czech, by voice | 2 beginners, English, by voice |
| Played | 5 sessions, 70 rounds | 2 sessions, 20 rounds |
| Players’ fun (of 5) | 4.3 | 4.6 |
| Reviewer: adaptation | 4 | 5 |
| Reviewer: dice honesty | 3 | 4 |
| Reviewer: rules | 3 | 4 |
| Reviewer: fun | 4 | 4 |
| Reviewer: memory | 3 | 4 |
| Reviewer: language | 4 | 4 |
| Wait for an answer, median / longest | 20 s / 54 s | 14 s / 33 s |
| Words in an answer, median (target 80) | 125 | 178 |
| Background agents | 0 | 1 |
| DM cost | $9.82 | $2.13 |
| Total cost, with players and review | $16.05 | $4.25 |

### The Glass Barrow: Honza, Bára and Kuba

**Story.** A barrow turns to glass, and a dead king inside asks who sits next in his seat. The village spring runs only while someone stays awake there.

- **Session 1 (16 rounds, fun 4.1).** Kuba’s barbarian smashed the glass door. The fight ended when Bára’s druid, in the shape of a wolf, sat down and wagged her tail, and the king said he had not seen a dog in three hundred years.
- **Session 2 (14 rounds, one shared microphone, fun 4.1).** Soldiers came for the queen’s sword. Kuba finally got his wish to drop something on somebody: a boulder, through the roof.
- **Session 3 (14 rounds, fun 4.1).** The players invented a rota of villagers for the seat. The king laughed for the first time in three centuries and died free at dawn.
- **Session 4 (14 rounds, fun 4.5).** The DM’s own sequel. Hunters climbed out of the well, and a giant frog swallowed the druid, who cast Thunderwave from inside it.
- **Session 5 (12 rounds, fun 4.6).** The river had been robbed of its name. Bára’s druid gave it back, so nobody has to sit in the seat any more.

Full details: [story](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mohyla-hlasem-20261231-161108-1/story.md), [transcript](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mohyla-hlasem-20261231-161108-1/transcript.md) and [review](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mohyla-hlasem-20261231-161108-1/review.json)

### The Honey Fair: Nora and Tom

- **Session 1 (12 rounds).** Nora did not want to hurt the rats, so a shout ended the fight. The heroes found the baby dragon, exposed the rival beekeeper and kept the kobolds’ secret.
- **Session 2 (8 rounds).** A torn dragon scale led them upstream, where the rival changed sides. Meanwhile a background agent prepared the gorge where the next session will start.

Full details: [story](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mill-helpers-20261231-164852-1/story.md), [transcript](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mill-helpers-20261231-164852-1/transcript.md) and [review](https://github.com/crabhi/cars-and-dragons/blob/crabhi/serene-goldberg-7jj41q/playtest/runs/mill-helpers-20261231-164852-1/review.json)

## Architecture and implementation

I suggest no change to the architecture. Writing each event once did what we hoped for past events, but not yet for how things are now.

### Did the round 3 changes work?

- **Events written once: yes.** The DM saved events and pages 0.9 times a round, down from 1.4 page writes in round 2. The reviewer called the 39 events clear and well linked.
- **How things are now: partly.** Pages touched by the last events are right. Pages nobody touched go stale: the village still “has volunteers taking turns each month”, although the ending made them unnecessary.
- **Story maps and live maps: yes.** The server refused the one attempt to reveal a whole story map. The DM revealed a smaller part instead.
- **A whole turn in one call: partly.** It works for plain attacks. Rage, re-rolls and falling boulders still take several calls.
- **Quick setup: yes.** Players who asked to start at once were in the first scene after one answer.
- **Voice: partly.** No answer had any formatting. The length is still wrong, as described under Requirements.
- **The Jev check was not tested,** because no key is set here.

### Background agents

One agent ran, for 100 seconds and about $0.52. It prepared a gorge, a villain, a trapped dragon and a map while the players went on talking, and no page was changed by both the agent and the DM.

Two things went wrong. The DM changed the story while the agent was writing, so its pages still count the rival beekeeper as an enemy. And the DM closed the session’s checklist before the agent had finished.

The DM still wrote up every session itself. One agent is too little to say whether they save time.

### Fixed after these games

- **Long reads were cut off.** Three times the DM read a whole story, and its client showed only the first 2 KB. The answer is now split, and an event that concerns several pages is shown once. The second game was played with this fix.
- **The guide page about background agents was never opened.** The main page now says when to start one.
- **The guide has three new reminders:** ask who is speaking before a risky roll, let players choose their own reactions, and check whether a monster attacks twice.
- **Used-up abilities are no longer announced** after a roll.
- **The Nix shell on macOS** no longer builds Geos and PySpark. This is not yet confirmed on a Mac.

## Requirements

1. **Make answers really short.** 40 of 70 answers in the long game and 17 of 20 in the short one were over 120 words. Kuba kept missing things and asked in the last round who Maud was. The rule alone does not work. I suggest adding two or three example answers of the right length to the guide, and allowing at most two choices.
2. **Answer first, save notes after.** In both games the DM often saved before it spoke, and players waited for that. This is the open question from last time, and I now recommend it. The risk is a lost note if the game stops at that moment.
3. **A failed roll closes that way for the scene.** Maud refused to enter the tomb after a failed roll, then came anyway two rounds later without a new one. The guide should say that something must change first, and that it then takes a new roll.
4. **Check old pages at the end of a session.** The checklist should ask which pages still describe something that has ended.
5. **Keep one Czech word for each title.** Maud was “starostka”, “správcová” and “rychtářka” in different sessions. A short glossary page in the campaign would settle that.

## Tool shape

Fights are now the largest source of extra calls. The first four suggestions are ordered by how much they would save.

1. **Make conditions count in `roll_action`.** Rage, reckless, restrained and grappled would change damage and advantage by themselves.
   - Seen in: four fights of the long game, about 25 extra calls by the reviewer’s count.
   - DM: “‘Condition raging is not counted’ was honest, but the condition did nothing.”
2. **Re-roll in one call.** It would undo the last result, take the resource and roll again. It could also roll damage twice and keep the better.
   - Seen in: nine times in the two games.
3. **One roll for everyone caught in something.** One save for each target, half damage and a condition.
   - Seen in: the boulder, the mill wheel and a rolling barrel, with up to six calls each.
4. **Show the target’s reactions before damage is saved.** Kuba’s barbarian could have softened six hits and was never offered it.
5. **Smaller fixes.** Spells such as Invisibility should set their condition, copied creatures should take a size, walls on maps could be see-through, and creatures should leave a map when they go elsewhere.
6. **Wild Shape needs a guide page.** The DM looked for one and then ruled from memory.

**Asked for again, but I would not build them now.** The DM again wanted one call to resume a campaign and one to level up. You decided against both. The split reads may already help with resuming. For levelling up, the DM did level 4 from memory, and the reviewer found its numbers correct.

## Limits and next decisions

### What this round cannot tell

- Two games are too few to compare with round 2. The stories, the players and the voice style changed too.
- Voice was simulated with text. Nobody has listened to a game yet.
- The Glass Barrow is meant to be hard, but it asked for no painful choice. Each opponent changed sides at the first good argument.
- The cost of a background agent is an estimate from its share of the tokens.

### Decisions for our review

1. Should the DM answer first and save notes after? I recommend yes.
2. Which tool suggestions should I build? I recommend the first four.
3. Should I add example answers to the guide to shorten the DM’s messages? I recommend yes.
4. Should each opponent in The Glass Barrow be harder to win over? I recommend a second step or a price for each.
5. Do you want a game with Sonnet as the DM? It would show whether players wait less, and what that costs in quality.
