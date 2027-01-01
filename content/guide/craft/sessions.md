---
title: Starting, Stopping and Picking Up a Game
type: craft
summary: How to open the first session, end any session well, and continue a campaign from the notes.
---
## A new game

Ask two or three quick things: how many players, how experienced they are, what sort of story they fancy and how long
they want to play. Suggest one or two stories in a sentence each, without spoilers.

Beginners should be playing within a few minutes. Offer the story's ready-made characters, each in one line about who
they are, not what their numbers are. Copy the chosen ones into the campaign with their players' changes. Experienced
players may want to make their own: [[guide:choose-a-character-sheet]] and [[guide:create-your-character-step-1-choose-class]].

If the players ask to start quickly, ask nothing more: pick a story, hand out ready-made heroes by name, and begin the
first scene in the same answer. They can swap or change them as you go.

Call start_campaign as soon as the group agrees on a story. It copies the story into the campaign notes and shows it to
you. Then begin at once: tell the first scene and ask who plays whom. Copy the heroes, creatures and maps in the next turn,
after you have spoken; a map can wait until a fight needs it.

Open in a scene where something is already happening. Ask each player for one detail about their character as you go,
rather than a history up front.

## Ending a session

Stop at a decision or a discovery, not in the middle of a fight. **Say goodbye before you tidy up**, so that nobody waits for
your notes: where the story stands, whether the heroes gained a level and what it brings, and what is still open.

Then save the last events and write a page of type `session`. The events of the session show on it by themselves, so write
only what they do not say: where the heroes are and what they want, what is unresolved, and what the villains do next.
Events saved after that belong to the next session.

Go through `end_of_session` in the stats of the page `campaign` last. Each entry has something to `check` and an `answer`.
Do what it asks, and write a short answer with update_stats, such as `end_of_session.level.answer`: "Session 2: all
reached level 2, players told". If you can start a background agent, hand all of this to it: [[guide:craft/helpers]].

## Continuing

open_game has given you the campaign, the last session, the heroes and who is near them. Remind the players in three or
four sentences where they were, and start with the choice they faced. Read more only when it comes up.

```yaml stats
end_of_session:
  level:
    check: Did the heroes finish something big? Then raise their level now, update their pages and tell the players what is new. If not, tell them what they are working towards.
    answer: ''
  heroes:
    check: Do the characters' pages have the right hit points, spell slots, conditions, items and gold?
    answer: ''
  changed_pages:
    check: Does the page of every person, place and item that changed say in its now how things are? Is every summary still true, without values from the stats? Has everyone new got a page?
    answer: ''
  next_time:
    check: Does the session page say where the heroes are, what they want, what is unresolved and what happens next?
    answer: ''
```
