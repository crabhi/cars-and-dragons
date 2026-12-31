---
title: Rhinoceros
type: monster
summary: 'Large Beast, Unaligned. CR 2, AC 13, HP 45. Attacks: Gore +7.'
---
### Actions
**Gore.** Melee Attack Roll: +7, reach 5 ft. Hit: 14 (2d8 + 5) Piercing damage. If target is a Large or smaller creature and the rhinoceros moved 20+ feet straight toward it immediately before the hit, the target takes an extra 9 (2d8) Piercing damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 13
initiative: -1
hp: 45
max_hp: 45
hp_dice: 6d10+12
speed: 40 ft.
senses: Passive Perception 11
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Gore
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+5, type: piercing}
  - {dice: 2d8, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
