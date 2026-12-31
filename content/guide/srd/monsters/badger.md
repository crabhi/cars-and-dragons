---
title: Badger
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 11, HP 5. Attacks: Bite +2.'
---
### Actions
**Bite.** Melee Attack Roll: +2, reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 11
initiative: 0
hp: 5
max_hp: 5
hp_dice: 1d4+3
speed: 20 ft., Burrow 5 ft.
skills: Perception +3
resistances: Poison
senses: Darkvision 30 ft.; Passive Perception 13
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 2
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
