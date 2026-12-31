---
title: Allosaurus
type: monster
summary: 'Large Beast (Dinosaur), Unaligned. CR 2, AC 13, HP 51. Attacks: Bite +6, Claws +6.'
---
### Actions
**Bite.** Melee Attack Roll: +6, reach 5 ft. Hit: 15 (2d10 + 4) Piercing damage.
**Claws.** Melee Attack Roll: +6, reach 5 ft. Hit: 8 (1d8 + 4) Slashing damage. If the target is a Large or smaller creature and the allosaurus moved 30+ feet straight toward it immediately before the hit, the target has the Prone condition, and the allosaurus can make one Bite attack against it.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 13
initiative: 1
hp: 51
max_hp: 51
hp_dice: 6d10+18
speed: 60 ft.
skills: Perception +5
senses: Passive Perception 15
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d10+4, type: piercing}
  reach: 5
- name: Claws
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d8+4, type: slashing}
  reach: 5
kind: Large Beast (Dinosaur), Unaligned
```
