---
title: Awakened Shrub
type: monster
summary: 'Small Plant, Neutral. CR 0, AC 9, HP 10. Attacks: Rake +1.'
---
### Actions
**Rake.** Melee Attack Roll: +1, reach 5 ft. Hit: 1 Slashing damage.

```yaml stats
abilities:
  str: {score: 3, mod: -4, save: -4}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 9
initiative: -1
hp: 10
max_hp: 10
hp_dice: 3d6
speed: 20 ft.
vulnerabilities: Fire
resistances: Piercing
senses: Passive Perception 10
languages: Common plus one other language
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Rake
  kind: melee
  bonus: 1
  damage:
  - {dice: '1', type: slashing}
  reach: 5
kind: Small Plant, Neutral
```
