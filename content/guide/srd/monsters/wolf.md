---
title: Wolf
type: monster
summary: 'Medium Beast, Unaligned. CR 1/4, AC 12, HP 11. Attacks: Bite +4.'
---
### Traits
**Pack Tactics.** The wolf has Advantage on attack rolls against a creature if at least one of the wolf’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage. If the target is a Medium or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 40 ft.
skills: Perception +5, Stealth +4
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  reach: 5
kind: Medium Beast, Unaligned
```
