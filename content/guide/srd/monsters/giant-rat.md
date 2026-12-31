---
title: Giant Rat
type: monster
summary: 'Small Beast, Unaligned. CR 1/8, AC 13, HP 7. Attacks: Bite +5.'
---
### Traits
**Pack Tactics.** The rat has Advantage on an attack roll against a creature if at least one of the rat’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Bite.** Melee Attack Roll: +5, reach 5 feet. Hit: 5 (1d4 + 3) Piercing damage.

```yaml stats
abilities:
  str: {score: 7, mod: -2, save: -2}
  dex: {score: 16, mod: 3, save: 5}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 13
initiative: 3
hp: 7
max_hp: 7
hp_dice: 2d6
speed: 30 ft., Climb 30 ft.
skills: Perception +2
senses: Darkvision 60 ft.; Passive Perception 12
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: piercing}
  reach: 5
kind: Small Beast, Unaligned
```
