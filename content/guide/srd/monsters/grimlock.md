---
title: Grimlock
type: monster
summary: 'Medium Aberration, Neutral Evil. CR 1/4, AC 11, HP 11. Attacks: Bone Cudgel +5.'
---
### Actions
**Bone Cudgel.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Bludgeoning damage plus 2 (1d4) Psychic damage.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 9, mod: -1, save: -1}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 6, mod: -2, save: -2}
ac: 11
initiative: 1
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 30 ft., Climb 30 ft.
skills: Athletics +5, Perception +3, Stealth +5
senses: Blindsight 30 ft.; Passive Perception 13
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bone Cudgel
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: bludgeoning}
  - {dice: 1d4, type: psychic}
  reach: 5
kind: Medium Aberration, Neutral Evil
```
