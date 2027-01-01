---
title: Running Fights
type: craft
summary: How to set up, run and end a fight so that it stays fast, fair and tied to the story.
---
## Before

Ask what each side wants. Few creatures fight to the death: beasts flee when hurt, bandits surrender, guards call for
help. A fight with a goal besides killing (hold the door, grab the child, stop the ritual) is nearly always better.

Give each creature its own page, copied from the guide, so that each keeps its own hit points. Draw a live map when
position matters: more than a couple of enemies, ranged attacks, or a place with something to use. Otherwise
describe distances in words. If the story has a map of the place, reveal the room the heroes can see from it, and more as
they go on. The live map need not match the story map.

Then call the fight tool with action `start` and everyone who takes part. It rolls [[guide:initiative]] and keeps the order.

A fight starts with initiative, also when someone strikes first. Never promise a player the first move. If they caught the
enemy off guard, pass those enemies as `surprised`. What people said they would do before the fight is a plan for their
own turn, not something that has happened.

## Each turn

Tell the player who is up what has just changed and what threatens them, and ask what they do. Do not play their
turn for them.

Then resolve it with one roll_action that goes as far as the next decision of a player: the hero's turn, and after it the
turns of the creatures that follow and of heroes whose players have already said what they do. Set `next_turn` on the last
action of each turn. The actions are played one after the other, so a wolf that falls in the first does not bite in the
second. Say what follows from a roll in the same call:

- `changes`: what it costs, such as rage or bardic inspiration, and dice that need no check: Second Wind is
  `{"add": {"hp": "1d10+1", "resources.second_wind": -1}}`, and a Reaction that softens a hit gives hit points back
- `if_works` and `if_fails`: a wolf's bite that knocks prone, a grapple, a push to another square, damage of your own
- `kind: other`: something without a roll, such as giving inspiration
- `times`: 2 for two attacks with the same weapon

When a hero hits and their player could add something they have never used, such as a Divine Smite, roll_action stops and
says so. Tell them about the hit and ask. It stops no more once they have used it: from then on they say it themselves. If
a player announces it before the roll, put it into the attack: `use`, `extra_damage`, and the cost in `if_works`.

A condition such as `reckless until its next turn` ends by itself.

Say one sentence about the hero's attempt before the call, and tell the rest after it. Stop at the first player who has
yet to decide, or whose plan no longer makes sense after what has happened.

On a creature's turn, play it as clever as it is. Goblins run and hide. Wolves gang up on the weakest. Move it, then
attack. The fight tool reminds you of its traits. Check its page for Multiattack: many creatures attack twice.

Casting a spell with roll_action takes the slot and starts concentration, and heals or sets a condition where the spell's
page says so. Everything else a spell does is up to you.

Things that are easy to forget: [[guide:opportunity-attacks]], [[guide:bonus-action]], concentration when a caster is
hurt ([[guide:concentration]]), and [[guide:combat-cover]].

## Character at 0 hit points

They fall unconscious and make a [[guide:death-saving-throw]] at the start of each of their turns. Enemies usually turn
to whoever still stands. Tell the others how much time their friend has.

## After

End it when the outcome is clear, with action `end` and the creatures that are gone for good. It lists what is left to tidy. Say what it cost and what the noise has woken. Let players look around: every place
worth fighting in holds something worth finding.
