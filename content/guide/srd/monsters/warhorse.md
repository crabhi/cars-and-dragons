---
title: Warhorse
type: monster
summary: 'Large Beast, Unaligned. CR 1/2, AC 11, HP 19. Attacks: Hooves +6.'
---
### Actions
**Hooves.** Melee Attack Roll: +6, reach 5 ft. Hit: 9 (2d4 + 4) Bludgeoning damage. If the target is a Large or smaller creature and the horse moved 20+ feet straight toward it immediately before the hit, the target takes an extra 5 (2d4) Bludgeoning damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 3}
  cha: {score: 7, mod: -2, save: -2}
ac: 11
initiative: 1
hp: 19
max_hp: 19
hp_dice: 3d10+3
speed: 60 ft.
senses: Passive Perception 11
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Hooves
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d4+4, type: bludgeoning}
  - {dice: 2d4, type: bludgeoning}
  reach: 5
kind: Large Beast, Unaligned
```
