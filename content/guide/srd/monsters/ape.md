---
title: Ape
type: monster
summary: 'Medium Beast, Unaligned. CR 1/2, AC 12, HP 19. Attacks: Fist +5, Rock (Recharge 6) +5.'
---
### Actions
**Multiattack.** The ape makes two Fist attacks.
**Fist.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Bludgeoning damage.
**Rock (Recharge 6).** Ranged Attack Roll: +5, range 25/50 ft. Hit: 10 (2d6 + 3) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 19
max_hp: 19
hp_dice: 3d8+6
speed: 30 ft., Climb 30 ft.
skills: Athletics +5, Perception +3
senses: Passive Perception 13
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Fist
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: bludgeoning}
  reach: 5
- name: Rock (Recharge 6)
  kind: ranged
  bonus: 5
  damage:
  - {dice: 2d6+3, type: bludgeoning}
  range: [25, 50]
kind: Medium Beast, Unaligned
```
