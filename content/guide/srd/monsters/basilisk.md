---
title: Basilisk
type: monster
summary: 'Medium Monstrosity, Unaligned. CR 3, AC 15, HP 52. Attacks: Bite +5.'
---
### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Piercing damage plus 7 (2d6) Poison damage.

### Bonus Actions
**Petrifying Gaze (Recharge 4–6).** Constitution Saving Throw: DC 12, each creature in a 30-foot Cone. If
the basilisk sees its reflection in the Cone, the basilisk must make this save. First Failure: The target has the Restrained condition and repeats the save at the end of its next turn if it is still Restrained, ending the effect on itself on a success. Second Failure: The target has the Petrified condition instead of the Restrained condition.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 7, mod: -2, save: -2}
ac: 15
initiative: -1
hp: 52
max_hp: 52
hp_dice: 8d8+16
speed: 20 ft.
senses: Darkvision 60 ft.; Passive Perception 9
languages: None
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: piercing}
  - {dice: 2d6, type: poison}
  reach: 5
save_actions:
- name: Petrifying Gaze (Recharge 4–6)
  ability: con
  dc: 12
  damage: []
  half_on_save: false
kind: Medium Monstrosity, Unaligned
```
