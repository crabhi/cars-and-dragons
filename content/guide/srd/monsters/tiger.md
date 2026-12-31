---
title: Tiger
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 13, HP 30. Attacks: Rend +5.'
---
### Actions
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage. If the target is a Large or smaller creature, it has the Prone condition.

### Bonus Actions
**Nimble Escape.** The tiger takes the Disengage or Hide action.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 3
hp: 30
max_hp: 30
hp_dice: 4d10+8
speed: 40 ft.
skills: Perception +3, Stealth +7
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: slashing}
  reach: 5
kind: Large Beast, Unaligned
```
