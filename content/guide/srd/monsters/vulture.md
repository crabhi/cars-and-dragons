---
title: Vulture
type: monster
summary: 'Medium Beast, Unaligned. CR 0, AC 10, HP 5. Attacks: Beak +2.'
---
### Traits
**Pack Tactics.** The vulture has Advantage on an attack roll against a creature if at least one of the vulture’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Beak.** Melee Attack Roll: +2, reach 5 ft. Hit: 2 (1d4) Piercing damage.

```yaml stats
abilities:
  str: {score: 7, mod: -2, save: -2}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 4, mod: -3, save: -3}
ac: 10
initiative: 0
hp: 5
max_hp: 5
hp_dice: 1d8+1
speed: 10 ft., Fly 50 ft.
skills: Perception +3
senses: Passive Perception 13
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Beak
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d4, type: piercing}
  reach: 5
kind: Medium Beast, Unaligned
```
