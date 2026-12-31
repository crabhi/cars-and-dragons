---
title: Mastiff
type: monster
summary: 'Medium Beast, Unaligned. CR 1/8, AC 12, HP 5. Attacks: Bite +3.'
---
### Actions
**Bite.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Piercing damage. If the target is a Medium or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 3}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 5
max_hp: 5
hp_dice: 1d8+1
speed: 40 ft.
skills: Perception +5
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+1, type: piercing}
  reach: 5
kind: Medium Beast, Unaligned
```
