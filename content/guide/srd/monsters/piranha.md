---
title: Piranha
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 13, HP 1. Attacks: Bite +5.'
---
### Traits
**Water Breathing.** The piranha can breathe only underwater.

### Actions
**Bite.** Melee Attack Roll: +5 (with Advantage if the target doesn’t have all its Hit Points), reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 9, mod: -1, save: -1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 2, mod: -4, save: -4}
ac: 13
initiative: 3
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 5 ft., Swim 40 ft.
senses: Darkvision 60 ft.; Passive Perception 8
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
