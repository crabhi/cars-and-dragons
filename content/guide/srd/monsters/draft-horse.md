---
title: Draft Horse
type: monster
summary: 'Large Beast, Unaligned. CR 1/4, AC 10, HP 15. Attacks: Hooves +6.'
---
### Actions
**Hooves.** Melee Attack Roll: +6, reach 5 ft. Hit: 6 (1d4 + 4) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 7, mod: -2, save: -2}
ac: 10
initiative: 0
hp: 15
max_hp: 15
hp_dice: 2d10+4
speed: 40 ft.
senses: Passive Perception 10
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Hooves
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d4+4, type: bludgeoning}
  reach: 5
kind: Large Beast, Unaligned
```
