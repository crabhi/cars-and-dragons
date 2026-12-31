---
title: Frog
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 11, HP 1. Attacks: Bite +3.'
---
### Traits
**Amphibious.** The frog can breathe air and water.
**Standing Leap.** The frog’s Long Jump is up to 10 feet and its High Jump is up to 5 feet with or without a running start.

### Actions
**Bite.** Melee Attack Roll: +3, reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 1, mod: -5, save: -5}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 8, mod: -1, save: -1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 3, mod: -4, save: -4}
ac: 11
initiative: 1
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 20 ft., Swim 20 ft.
skills: Perception +1, Stealth +3
senses: Darkvision 30 ft.; Passive Perception 11
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 3
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
