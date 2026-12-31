---
title: Ogre
type: monster
summary: 'Large Giant, Chaotic Evil. CR 2, AC 11, HP 68. Attacks: Greatclub +6, Javelin +6.'
---
### Actions
**Greatclub.** Melee Attack Roll: +6, reach 5 ft. Hit: 13 (2d8 + 4) Bludgeoning damage.
**Javelin.** Melee or Ranged Attack Roll: +6, reach 5 ft. or range 30/120 ft. Hit: 11 (2d6 + 4) Piercing damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 7, mod: -2, save: -2}
ac: 11
initiative: -1
hp: 68
max_hp: 68
hp_dice: 8d10+24
speed: 40 ft.
gear: Greatclub, Javelins (3)
senses: Darkvision 60 ft.; Passive Perception 8
languages: Common, Giant
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Greatclub
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d8+4, type: bludgeoning}
  reach: 5
- name: Javelin
  kind: melee or ranged
  bonus: 6
  damage:
  - {dice: 2d6+4, type: piercing}
  reach: 5
  range: [30, 120]
kind: Large Giant, Chaotic Evil
```
