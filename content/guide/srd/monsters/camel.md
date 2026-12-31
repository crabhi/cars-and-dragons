---
title: Camel
type: monster
summary: 'Large Beast, Unaligned. CR 1/8, AC 10, HP 17. Attacks: Bite +4.'
---
### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 17, mod: 3, save: 5}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 10
initiative: -1
hp: 17
max_hp: 17
hp_dice: 2d10+6
speed: 50 ft.
senses: Darkvision 60 ft.; Passive Perception 10
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: bludgeoning}
  reach: 5
kind: Large Beast, Unaligned
```
