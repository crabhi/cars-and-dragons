---
title: Dire Wolf
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 14, HP 22. Attacks: Bite +5.'
---
### Traits
**Pack Tactics.** The wolf has Advantage on an attack roll against a creature if at least one of the wolf’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 8 (1d10 + 3) Piercing damage. If the target is a Large or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 14
initiative: 2
hp: 22
max_hp: 22
hp_dice: 3d10+6
speed: 50 ft.
skills: Perception +5, Stealth +4
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d10+3, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
