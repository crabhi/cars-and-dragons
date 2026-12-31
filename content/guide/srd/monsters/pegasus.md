---
title: Pegasus
type: monster
summary: 'Large Celestial, Chaotic Good. CR 2, AC 12, HP 59. Attacks: Hooves +6.'
---
### Actions
**Hooves.** Melee Attack Roll: +6, reach 5 ft. Hit: 7 (1d6 + 4) Bludgeoning damage plus 5 (2d4) Radiant damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 4}
  con: {score: 16, mod: 3, save: 5}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 15, mod: 2, save: 4}
  cha: {score: 13, mod: 1, save: 3}
ac: 12
initiative: 2
hp: 59
max_hp: 59
hp_dice: 7d10+21
speed: 60 ft., Fly 90 ft.
skills: Perception +6
senses: Passive Perception 16
languages: Understands Celestial, Common, Elvish, and Sylvan but can’t speak
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Hooves
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d6+4, type: bludgeoning}
  - {dice: 2d4, type: radiant}
  reach: 5
kind: Large Celestial, Chaotic Good
```
