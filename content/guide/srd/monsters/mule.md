---
title: Mule
type: monster
summary: 'Medium Beast, Unaligned. CR 1/8, AC 10, HP 11. Attacks: Hooves +4.'
---
### Traits
**Beast of Burden.** The mule counts as one size larger for the purpose of determining its carrying capacity.

### Actions
**Hooves.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 4}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 10
initiative: 0
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 40 ft.
senses: Passive Perception 10
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Hooves
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: bludgeoning}
  reach: 5
kind: Medium Beast, Unaligned
```
