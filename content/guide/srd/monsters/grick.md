---
title: Grick
type: monster
summary: 'Medium Aberration, Unaligned. CR 2, AC 14, HP 54. Attacks: Beak +4, Tentacles +4.'
---
### Actions
**Multiattack.** The grick makes one Beak attack and one Tentacles attack.
**Beak.** Melee Attack Roll: +4, reach 5 ft. Hit: 9 (2d6 + 2) Piercing damage.
**Tentacles.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (1d10 + 2) Slashing damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 12) from all four tentacles.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 5, mod: -3, save: -3}
ac: 14
initiative: 2
hp: 54
max_hp: 54
hp_dice: 12d8
speed: 30 ft., Climb 30 ft.
skills: Stealth +4
senses: Darkvision 60 ft.; Passive Perception 12
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Beak
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d6+2, type: piercing}
  reach: 5
- name: Tentacles
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d10+2, type: slashing}
  reach: 5
kind: Medium Aberration, Unaligned
```
