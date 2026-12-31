---
title: Stirge
type: monster
summary: 'Tiny Monstrosity, Unaligned. CR 1/8, AC 13, HP 5. Attacks: Proboscis +5.'
---
### Actions
**Proboscis.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Piercing damage, and the stirge attaches to the target. While attached, the stirge can’t make Proboscis attacks, and the target takes 5 (2d4) Necrotic damage at the start of each of the stirge’s turns. The stirge can detach itself by spending 5 feet of its movement. The target or a creature within 5 feet of it can detach the stirge as an action.

```yaml stats
abilities:
  str: {score: 4, mod: -3, save: -3}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 6, mod: -2, save: -2}
ac: 13
initiative: 3
hp: 5
max_hp: 5
hp_dice: 2d4
speed: 10 ft., Fly 40 ft.
senses: Darkvision 60 ft.; Passive Perception 9
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Proboscis
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: piercing}
  - {dice: 2d4, type: necrotic}
  reach: 5
kind: Tiny Monstrosity, Unaligned
```
