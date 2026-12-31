---
title: Wyvern
type: monster
summary: 'Large Dragon, Unaligned. CR 6, AC 14, HP 127. Attacks: Bite +7, Sting +7.'
---
### Actions
**Multiattack.** The wyvern makes one Bite attack and one Sting attack.
**Bite.** Melee Attack Roll: +7, reach 5 ft. Hit: 13 (2d8 + 4) Piercing damage.
**Sting.** Melee Attack Roll: +7, reach 10 ft. Hit: 11 (2d6 + 4) Piercing damage plus 24 (7d6) Poison damage, and the target has the Poisoned condition until the start of the wyvern’s next turn.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 14
initiative: 0
hp: 127
max_hp: 127
hp_dice: 15d10+45
speed: 30 ft., Fly 80 ft.
skills: Perception +4
senses: Darkvision 120 ft.; Passive Perception 14
languages: None
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+4, type: piercing}
  reach: 5
- name: Sting
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: piercing}
  - {dice: 7d6, type: poison}
  reach: 10
kind: Large Dragon, Unaligned
```
