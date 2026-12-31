---
title: Cockatrice
type: monster
summary: 'Small Monstrosity, Unaligned. CR 1/2, AC 11, HP 22. Attacks: Petrifying Bite +3.'
---
### Actions
**Petrifying Bite.** Melee Attack Roll: +3, reach 5 ft. Hit: 3 (1d4 + 1) Piercing damage. If the target is a creature, it is subjected to the following effect. Constitution Saving Throw: DC 11. First Failure: The target has the Restrained condition. The target repeats the save at the end of its next turn if it is still Restrained, ending the effect on itself on a success. Second Failure: The target has the Petrified condition, instead of the Restrained condition, for 24 hours.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 11
initiative: 1
hp: 22
max_hp: 22
hp_dice: 5d6+5
speed: 20 ft., Fly 40 ft.
immunities: Petrified
senses: Darkvision 60 ft.; Passive Perception 11
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Petrifying Bite
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d4+1, type: piercing}
  reach: 5
kind: Small Monstrosity, Unaligned
```
