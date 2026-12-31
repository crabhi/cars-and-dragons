---
title: Giant Toad
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 11, HP 39. Attacks: Bite +4.'
---
### Traits
**Amphibious.** The toad can breathe air and water.
**Standing Leap.** The toad’s Long Jump is up to 20 feet and its High Jump is up to 10 feet with or without a running start.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage plus 5 (2d4) Poison damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 12).
**Swallow.** The toad swallows a Medium or smaller target it is grappling. While swallowed, the target isn’t Grappled but has the Blinded and Restrained conditions, and it has Total Cover against attacks and other effects outside the toad. In addition, the target takes 10 (3d6) Acid damage at the end of each of the toad’s turns. The toad can have only one target swallowed at a time, and it can’t use Bite while it has a swallowed target. If the
toad dies, a swallowed creature is no longer Restrained and can escape from the corpse using 5 feet of movement, exiting with the Prone condition.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 11
initiative: 1
hp: 39
max_hp: 39
hp_dice: 6d10+6
speed: 30 ft., Swim 30 ft.
senses: Darkvision 60 ft.; Passive Perception 10
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 2d4, type: poison}
  reach: 5
kind: Large Beast, Unaligned
```
