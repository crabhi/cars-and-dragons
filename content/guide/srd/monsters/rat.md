---
title: Rat
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 10, HP 1. Attacks: Bite +2.'
---
### Traits
**Agile.** The rat doesn’t provoke an Opportunity Attack when it moves out of an enemy’s reach.

### Actions
**Bite.** Melee Attack Roll: +2, reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 9, mod: -1, save: -1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 10
initiative: 0
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 20 ft., Climb 20 ft.
skills: Perception +2
senses: Darkvision 30 ft.; Passive Perception 12
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 2
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
