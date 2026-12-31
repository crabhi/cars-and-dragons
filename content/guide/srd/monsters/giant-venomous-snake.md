---
title: Giant Venomous Snake
type: monster
summary: 'Medium Beast, Unaligned. CR 1/4, AC 14, HP 11. Attacks: Bite +6.'
---
### Actions
**Bite.** Melee Attack Roll: +6, reach 10 ft. Hit: 6 (1d4 + 4) Piercing damage plus 4 (1d8) Poison damage.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 18, mod: 4, save: 4}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 14
initiative: 4
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 40 ft., Swim 40 ft.
skills: Perception +2
senses: Blindsight 10 ft.; Passive Perception 12
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d4+4, type: piercing}
  - {dice: 1d8, type: poison}
  reach: 10
kind: Medium Beast, Unaligned
```
