---
title: Crocodile
type: monster
summary: 'Large Beast, Unaligned. CR 1/2, AC 12, HP 13. Attacks: Bite +4.'
---
### Traits
**Hold Breath.** The crocodile can hold its breath for 1 hour.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Piercing damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 12). While Grappled, the target has the Restrained condition.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 13, mod: 1, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 12
initiative: 0
hp: 13
max_hp: 13
hp_dice: 2d10+2
speed: 20 ft., Swim 30 ft.
skills: Stealth +2
senses: Passive Perception 10
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
