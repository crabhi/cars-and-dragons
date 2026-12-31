---
title: Giant Bat
type: monster
summary: 'Large Beast, Unaligned. CR 1/4, AC 13, HP 22. Attacks: Bite +5.'
---
### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Piercing damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 13
initiative: 3
hp: 22
max_hp: 22
hp_dice: 4d10
speed: 10 ft., Fly 60 ft.
senses: Blindsight 120 ft.; Passive Perception 11
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
