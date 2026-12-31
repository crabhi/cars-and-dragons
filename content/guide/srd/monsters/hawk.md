---
title: Hawk
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 13, HP 1. Attacks: Talons +5.'
---
### Actions
**Talons.** Melee Attack Roll: +5, reach 5 ft. Hit: 1 Slashing damage.

```yaml stats
abilities:
  str: {score: 5, mod: -3, save: -3}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 8, mod: -1, save: -1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 6, mod: -2, save: -2}
ac: 13
initiative: 3
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 10 ft., Fly 60 ft.
skills: Perception +6
senses: Passive Perception 16
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Talons
  kind: melee
  bonus: 5
  damage:
  - {dice: '1', type: slashing}
  reach: 5
kind: Tiny Beast, Unaligned
```
