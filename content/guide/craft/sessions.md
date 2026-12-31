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

Call start_campaign as soon as the group agrees on a story. It copies the story into the campaign notes. Read all of it in
one call before the first scene: a fact about one place is often on the page of another.

Open in a scene where something is already happening. Ask each player for one detail about their character as you go,
rather than a history up front.

## Ending a session

Stop at a decision or a discovery, not in the middle of a fight. Write a page of type `session` with what happened,
what the characters hold and owe, what is unresolved, and what the villains do next.

Then go through `end_of_session` in the stats of the page `campaign`. Each entry has something to `check` and an `answer`.
Do what it asks, and write a short answer with update_stats, such as `end_of_session.level.answer`: "Session 2: all
reached level 2, players told". Do it while the players are still there, because some of it is for them.

## Continuing

Find the campaign. Read the page `campaign`, the last session page and the characters, then remind the players in three or four sentences
where they were. Start with the choice they faced.

```yaml stats
end_of_session:
  level:
    check: Did the heroes finish something big? Then raise their level now, update their pages and tell the players what is new. If not, tell them what they are working towards.
    answer: ''
  heroes:
    check: Do the characters' pages have the right hit points, spell slots, conditions, items and gold?
    answer: ''
  changed_pages:
    check: Does the page of every person, place and item that changed say how things are now, in its summary too? Has everyone new got a page?
    answer: ''
  next_time:
    check: Does the session page say where the heroes are, what they want, what is unresolved and what happens next?
    answer: ''
```
