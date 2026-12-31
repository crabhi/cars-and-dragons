---
title: Hippopotamus
type: monster
summary: 'Large Beast, Unaligned. CR 4, AC 14, HP 82. Attacks: Bite +7.'
---
### Traits
**Hold Breath.** The hippopotamus can hold its breath for 10 minutes.

### Actions
**Multiattack.** The hippopotamus makes two Bite attacks.
**Bite.** Melee Attack Roll: +7, reach 5 ft. Hit: 16 (2d10 + 5) Piercing damage.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 7}
  dex: {score: 7, mod: -2, save: -2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 4, mod: -3, save: -3}
ac: 14
initiative: -2
hp: 82
max_hp: 82
hp_dice: 11d10+22
speed: 30 ft., Swim 30 ft.
skills: Perception +3
senses: Passive Perception 13
languages: None
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d10+5, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
