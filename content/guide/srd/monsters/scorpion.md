---
title: Scorpion
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 11, HP 1. Attacks: Sting +2.'
---
### Actions
**Sting.** Melee Attack Roll: +2, reach 5 ft. Hit: 1 Piercing damage plus 3 (1d6) Poison damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 8, mod: -1, save: -1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 2, mod: -4, save: -4}
ac: 11
initiative: 0
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 10 ft.
senses: Blindsight 10 ft.; Passive Perception 9
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Sting
  kind: melee
  bonus: 2
  damage:
  - {dice: '1', type: piercing}
  - {dice: 1d6, type: poison}
  reach: 5
kind: Tiny Beast, Unaligned
```
