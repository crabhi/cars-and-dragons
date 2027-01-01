# Agent dungeon master: fourth playtests, shorter waits

2027-01-01

Players now wait about half as long or less, with the same models. In the long Czech game the silence before an answer fell from 18 to 9 seconds, and in the short English game from 14 to 5. Most of the gain comes from the dungeon master (DM) speaking before it saves its notes. The reviewer's scores are a little higher in the long game and a little lower in the short one. Answers are still too long.

## What players wait for now

I replayed the first three sessions of the long Czech campaign and both sessions of the short game, with the same players, opening lines and models as in round 3. The DM chose The Silent Mill for the short game this time, and The Honey Fair in round 3.

|  | Czech, round 3 | Czech, now | Short, round 3 | Short, now (2 games) |
| --- | --- | --- | --- | --- |
| Turns | 44 | 44 | 20 | 40 |
| Silence, median | 17.9 s | 8.5 s | 13.6 s | 5 s |
| Silence, slowest tenth starts at | 29.6 s | 13.8 s | 30.5 s | 11 s |
| Longest silence | 51.7 s | 20.7 s | 32.4 s | 17.4 s |
| Until the DM has finished its notes, median | 17.9 s | 13.5 s | 14.0 s | 10.6 s |
| Dice rolls by the DM | 39 | 30 | 14 | 21 and 14 |
| Reviewer, average of six scores | 3.5 | 3.7 | 4.2 | 3.8 and 4.0 |

Silence is the time in which listening players hear nothing. I assumed that speech takes 2.5 words per second, so the DM can save or roll while its words are read aloud. Reading gives about the same cover. The round 3 scores for the Czech game cover all five of its sessions.

## What changed

### The DM speaks first

- **Nothing to roll:** it tells what happens, saves that while the players listen, and ends with the question.
- **Something to roll:** it says one sentence about the attempt, rolls, and tells the result. The story of it is saved in a later turn.

It took three tries to get this right, and two lessons went into the guide:

- **Words between two tool calls can get lost.** In the first try, the DM told the result of a roll and then saved it, and the players never saw the result. So it may not tell anything there.
- **Speed must not cost dice.** In the second try the DM was fast because it stopped rolling: the first Czech session had no roll, against 13 in round 3. Now it first decides whether the dice have a say.

### Fewer and shorter calls

- **Opening a game takes one call.** `open_game` replaces `list_campaigns`. It brings the guide, the last session, the heroes and whoever is near them. Resuming took 6 to 10 seconds, against 15 to 46 in round 3.
- **`roll_action` plays several turns.** It goes up to the next decision of a player, with what each result leads to, repeated attacks, and one damage roll for everyone caught in something. If one action has a mistake, nothing is rolled.
- **Rage, reckless attacks and durations count by themselves.** Healing and reactions roll their dice in the same call.
- **`save_event` also changes stats,** and the short name of a page is enough.

## What the games showed

- **The Glass Barrow.** The heroes won over the ghost, the prior and the king's rivals, and had the houses take turns on the king's seat, with a pub on the hill so that nobody sits there alone.
- **The Silent Mill,** twice. In one game a beginner asked a drowned man what he wanted instead of fighting him, and rolled a 20.

The transcripts and reviews are in `playtest/runs`.

### Still not good

1. **Answers are too long.** The median is 138 words in Czech and about 160 in English, against 80 asked. Example answers in the guide did not help. I have now said that 80 words are for the whole table and not for each player, which is not tested yet.
2. **One result got lost.** The Czech players never heard how Isaura answered them. The save tool now reminds the DM to tell it.
3. **Goodbyes came late.** The DM tidied up its notes while players wanted to leave. The guide now puts the goodbye first.
4. **Turns end too early.** The DM passes the turn together with the hero's attack, so a player hears too late that a hit could have become a Divine Smite.
5. **Notes can wait too long.** Four turns in a row had rolls, so four turns of invented story were unsaved. Now the DM saves with the fourth roll at the latest.

The fixes for 1, 2, 3 and 5 came after these games. Tests cover the tools, but no game has been played with these fixes.

### What these numbers cannot tell

- Three games are few. The dice and the players' choices differ each time, and so does the number of fights.
- Voice was simulated with text. A real voice client can start speaking before an answer is complete, so the first words may come sooner than measured here.

## Decisions for our review

1. Should each opponent in The Glass Barrow be harder to win over? I recommend yes, with a second step or a price for each. This time all of them gave in on the first day again, and the last session had one roll.
2. Should `roll_action` stop after a hero's hit when the player could add something, such as a Divine Smite? It is fairer to players who do not know the rules, but each such hit costs another question. I recommend yes, but only until the player has used the ability once.
