---
title: Owlbear
type: monster
summary: 'Large Monstrosity, Unaligned. CR 3, AC 13, HP 59. Attacks: Rend +7.'
---
### Actions
**Multiattack.** The owlbear makes two Rend attacks.
**Rend.** Melee Attack Roll: +7, reach 5 ft. Hit: 14 (2d8 + 5) Slashing damage.

```yaml stats
abilities:
  str: {score: 20, mod: 5, save: 5}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 13
initiative: 1
hp: 59
max_hp: 59
hp_dice: 7d10+21
speed: 40 ft., Climb 40 ft.
skills: Perception +5
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+5, type: slashing}
  reach: 5
kind: Large Monstrosity, Unaligned
```
