---
title: Weasel
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 13, HP 1. Attacks: Bite +5.'
---
### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 3, mod: -4, save: -4}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 8, mod: -1, save: -1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 3, mod: -4, save: -4}
ac: 13
initiative: 3
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 30 ft., Climb 30 ft.
skills: Acrobatics +5, Perception +3, Stealth +5
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
