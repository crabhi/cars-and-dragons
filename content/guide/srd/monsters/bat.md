---
title: Bat
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 12, HP 1. Attacks: Bite +4.'
---
### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 8, mod: -1, save: -1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 4, mod: -3, save: -3}
ac: 12
initiative: 2
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 5 ft., Fly 30 ft.
senses: Blindsight 60 ft.; Passive Perception 11
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
