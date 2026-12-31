---
title: Elk
type: monster
summary: 'Large Beast, Unaligned. CR 1/4, AC 10, HP 11. Attacks: Ram +5.'
---
### Actions
**Ram.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Bludgeoning damage. If the target is a Large or smaller creature and the elk moved 20+ feet straight toward it immediately before the hit, the target takes an extra 3 (1d6) Bludgeoning damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 10
initiative: 0
hp: 11
max_hp: 11
hp_dice: 2d10
speed: 50 ft.
skills: Perception +2
senses: Darkvision 60 ft.; Passive Perception 12
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Ram
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: bludgeoning}
  - {dice: 1d6, type: bludgeoning}
  reach: 5
kind: Large Beast, Unaligned
```
