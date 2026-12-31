---
title: Guard
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1/8, AC 16, HP 11. Attacks: Spear +3.'
---
### Actions
**Spear.** Melee or Ranged Attack Roll: +3, reach 5 ft. or range 20/60 ft. Hit: 4 (1d6 + 1) Piercing damage.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 16
initiative: 1
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 30 ft.
skills: Perception +2
gear: Chain Shirt, Shield, Spear
senses: Passive Perception 12
languages: Common
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Spear
  kind: melee or ranged
  bonus: 3
  damage:
  - {dice: 1d6+1, type: piercing}
  reach: 5
  range: [20, 60]
kind: Medium or Small Humanoid, Neutral
```
