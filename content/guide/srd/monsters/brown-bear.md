---
title: Brown Bear
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 11, HP 22. Attacks: Bite +5, Claw +5.'
---
### Actions
**Multiattack.** The bear makes one Bite attack and one Claw attack.
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage.
**Claw.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Slashing damage. If the target is a Large or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 11
initiative: 1
hp: 22
max_hp: 22
hp_dice: 3d10+6
speed: 40 ft., Climb 30 ft.
skills: Perception +3
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  reach: 5
- name: Claw
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: slashing}
  reach: 5
kind: Large Beast, Unaligned
```
