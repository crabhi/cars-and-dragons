---
title: Griffon
type: monster
summary: 'Large Monstrosity, Unaligned. CR 2, AC 12, HP 59. Attacks: Rend +6.'
---
### Actions
**Multiattack.** The griffon makes two Rend attacks.
**Rend.** Melee Attack Roll: +6, reach 5 ft. Hit: 8 (1d8 + 4) Piercing damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 14) from both of the griffon’s front claws.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 12
initiative: 2
hp: 59
max_hp: 59
hp_dice: 7d10+21
speed: 30 ft., Fly 80 ft.
skills: Perception +5
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d8+4, type: piercing}
  reach: 5
kind: Large Monstrosity, Unaligned
```
