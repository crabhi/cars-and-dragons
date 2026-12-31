---
title: Plesiosaurus
type: monster
summary: 'Large Beast (Dinosaur), Unaligned. CR 2, AC 13, HP 68. Attacks: Bite +6.'
---
### Traits
**Hold Breath.** The plesiosaurus can hold its breath for 1 hour.

### Actions
**Bite.** Melee Attack Roll: +6, reach 10 ft. Hit: 11 (2d6 + 4) Piercing damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 13
initiative: 2
hp: 68
max_hp: 68
hp_dice: 8d10+24
speed: 20 ft., Swim 40 ft.
skills: Perception +3, Stealth +4
senses: Passive Perception 13
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+4, type: piercing}
  reach: 10
kind: Large Beast (Dinosaur), Unaligned
```
