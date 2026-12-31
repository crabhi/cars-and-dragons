---
title: Giant Wolf Spider
type: monster
summary: 'Medium Beast, Unaligned. CR 1/4, AC 13, HP 11. Attacks: Bite +5.'
---
### Traits
**Spider Climb.** The spider can climb difficult surfaces, including along ceilings, without needing to make an ability check.

### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Piercing damage plus 5 (2d4) Poison damage.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 4, mod: -3, save: -3}
ac: 13
initiative: 3
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 40 ft., Climb 40 ft.
skills: Perception +3, Stealth +7
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: piercing}
  - {dice: 2d4, type: poison}
  reach: 5
kind: Medium Beast, Unaligned
```
