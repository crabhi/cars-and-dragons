---
title: Hyena
type: monster
summary: 'Medium Beast, Unaligned. CR 0, AC 11, HP 5. Attacks: Bite +2.'
---
### Traits
**Pack Tactics.** The hyena has Advantage on an attack roll against a creature if at least one of the hyena’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Bite.** Melee Attack Roll: +2, reach 5 ft. Hit: 3 (1d6) Piercing damage.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 11
initiative: 1
hp: 5
max_hp: 5
hp_dice: 1d8+1
speed: 50 ft.
skills: Perception +3
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d6, type: piercing}
  reach: 5
kind: Medium Beast, Unaligned
```
