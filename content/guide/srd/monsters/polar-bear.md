---
title: Polar Bear
type: monster
summary: 'Large Beast, Unaligned. CR 2, AC 12, HP 42. Attacks: Rend +7.'
---
### Actions
**Multiattack.** The bear makes two Rend attacks.
**Rend.** Melee Attack Roll: +7, reach 5 ft. Hit: 9 (1d8 + 5) Slashing damage.

```yaml stats
abilities:
  str: {score: 20, mod: 5, save: 5}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 42
max_hp: 42
hp_dice: 5d10+15
speed: 40 ft., Swim 40 ft.
skills: Perception +5, Stealth +4
resistances: Cold
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d8+5, type: slashing}
  reach: 5
kind: Large Beast, Unaligned
```
