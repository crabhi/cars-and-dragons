---
title: Giant Scorpion
type: monster
summary: 'Large Beast, Unaligned. CR 3, AC 15, HP 52. Attacks: Claw +5, Sting +5.'
---
### Actions
**Multiattack.** The scorpion makes two Claw attacks and one Sting attack.
**Claw.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Bludgeoning damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 13) from one of two claws.
**Sting.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage plus 11 (2d10) Poison damage.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 9, mod: -1, save: -1}
  cha: {score: 3, mod: -4, save: -4}
ac: 15
initiative: 1
hp: 52
max_hp: 52
hp_dice: 7d10+14
speed: 40 ft.
senses: Blindsight 60 ft.; Passive Perception 9
languages: None
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: bludgeoning}
  reach: 5
- name: Sting
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  - {dice: 2d10, type: poison}
  reach: 5
kind: Large Beast, Unaligned
```
