---
title: Giant Goat
type: monster
summary: 'Large Beast, Unaligned. CR 1/2, AC 11, HP 19. Attacks: Ram +5.'
---
### Actions
**Ram.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Bludgeoning damage. If the target is a Large or smaller creature and the goat moved 20+ feet straight toward it immediately before the hit, the target takes an extra 5 (2d4) Bludgeoning damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 5}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 11
initiative: 1
hp: 19
max_hp: 19
hp_dice: 3d10+3
speed: 40 ft., Climb 30 ft.
skills: Perception +3
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Ram
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: bludgeoning}
  - {dice: 2d4, type: bludgeoning}
  reach: 5
kind: Large Beast, Unaligned
```
