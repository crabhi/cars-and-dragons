---
title: Hill Giant
type: monster
summary: 'Huge Giant, Chaotic Evil. CR 5, AC 13, HP 105. Attacks: Tree Club +8, Trash Lob +8.'
---
### Actions
**Multiattack.** The giant makes two attacks, using Tree Club or Trash Lob in any combination.
**Tree Club.** Melee Attack Roll: +8, reach 10 ft. Hit: 18 (3d8 + 5) Bludgeoning damage. If the target is a Large or smaller creature, it has the Prone condition.
**Trash Lob.** Ranged Attack Roll: +8, range 60/240 ft. Hit: 16 (2d10 + 5) Bludgeoning damage, and the target has the Poisoned condition until the end of its next turn.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 19, mod: 4, save: 4}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 9, mod: -1, save: -1}
  cha: {score: 6, mod: -2, save: -2}
ac: 13
initiative: 2
hp: 105
max_hp: 105
hp_dice: 10d12+40
speed: 40 ft.
skills: Perception +2
senses: Passive Perception 12
languages: Giant
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Tree Club
  kind: melee
  bonus: 8
  damage:
  - {dice: 3d8+5, type: bludgeoning}
  reach: 10
- name: Trash Lob
  kind: ranged
  bonus: 8
  damage:
  - {dice: 2d10+5, type: bludgeoning}
  range: [60, 240]
kind: Huge Giant, Chaotic Evil
```
