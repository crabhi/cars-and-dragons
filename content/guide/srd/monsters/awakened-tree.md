---
title: Awakened Tree
type: monster
summary: 'Huge Plant, Neutral. CR 2, AC 13, HP 59. Attacks: Slam +6.'
---
### Actions
**Slam.** Melee Attack Roll: +6, reach 10 ft. Hit: 14 (3d6 + 4) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 6, mod: -2, save: -2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 7, mod: -2, save: -2}
ac: 13
initiative: -2
hp: 59
max_hp: 59
hp_dice: 7d12+14
speed: 20 ft.
vulnerabilities: Fire
resistances: Bludgeoning, Piercing
senses: Passive Perception 10
languages: Common plus one other language
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Slam
  kind: melee
  bonus: 6
  damage:
  - {dice: 3d6+4, type: bludgeoning}
  reach: 10
kind: Huge Plant, Neutral
```
