---
title: Manticore
type: monster
summary: 'Large Monstrosity, Lawful Evil. CR 3, AC 14, HP 68. Attacks: Rend +5, Tail Spike +5.'
---
### Actions
**Multiattack.** The manticore makes three attacks, using Rend or Tail Spike in any combination.
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Slashing damage.
**Tail Spike.** Ranged Attack Roll: +5, range 100/200 ft. Hit: 7 (1d8 + 3) Piercing damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 14
initiative: 3
hp: 68
max_hp: 68
hp_dice: 8d10+24
speed: 30 ft., Fly 50 ft.
senses: Darkvision 60 ft.; Passive Perception 11
languages: Common
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: slashing}
  reach: 5
- name: Tail Spike
  kind: ranged
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  range: [100, 200]
kind: Large Monstrosity, Lawful Evil
```
