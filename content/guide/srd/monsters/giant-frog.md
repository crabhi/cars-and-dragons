---
title: Giant Frog
type: monster
summary: 'Medium Beast, Unaligned. CR 1/4, AC 11, HP 18. Attacks: Bite +3.'
---
### Traits
**Amphibious.** The frog can breathe air and water.
**Standing Leap.** The frog’s Long Jump is up to 20 feet and its High Jump is up to 10 feet with or without a running start.

### Actions
**Bite.** Melee Attack Roll: +3, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 11).
**Swallow.** The frog swallows a Small or smaller target it is grappling. While swallowed, the target isn’t Grappled but has the Blinded and Restrained conditions, and it has Total Cover against attacks and other effects outside the frog. While swallowing the target, the frog can’t use Bite, and if the frog dies, the swallowed target is no longer Restrained and can escape from the corpse using 5 feet of movement, exiting with the Prone condition. At the end of the frog’s next turn, the swallowed target
takes 5 (2d4) Acid damage. If that damage doesn’t kill it, the frog disgorges it, causing it to exit Prone.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 11
initiative: 1
hp: 18
max_hp: 18
hp_dice: 4d8
speed: 30 ft., Swim 30 ft.
skills: Perception +2, Stealth +4
senses: Darkvision 30 ft.; Passive Perception 12
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+2, type: piercing}
  reach: 5
kind: Medium Beast, Unaligned
```
