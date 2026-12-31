---
title: Venomous Snake
type: monster
summary: 'Tiny Beast, Unaligned. CR 1/8, AC 12, HP 5. Attacks: Bite +4.'
---
### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Piercing damage plus 3 (1d6) Poison damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 12
initiative: 2
hp: 5
max_hp: 5
hp_dice: 2d4
speed: 30 ft., Swim 30 ft.
senses: Blindsight 10 ft.; Passive Perception 10
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: piercing}
  - {dice: 1d6, type: poison}
  reach: 5
kind: Tiny Beast, Unaligned
```
