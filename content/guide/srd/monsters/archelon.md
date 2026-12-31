---
title: Archelon
type: monster
summary: 'Huge Beast (Dinosaur), Unaligned. CR 4, AC 17, HP 90. Attacks: Bite +6.'
---
### Traits
**Amphibious.** The archelon can breathe air and water.

### Actions
**Multiattack.** The archelon makes two Bite attacks.
**Bite.** Melee Attack Roll: +6, reach 5 ft. Hit: 14 (3d6 + 4) Piercing damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 4, mod: -3, save: -3}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 6, mod: -2, save: -2}
ac: 17
initiative: 3
hp: 90
max_hp: 90
hp_dice: 12d12+12
speed: 20 ft., Swim 80 ft.
skills: Stealth +5
senses: Passive Perception 12
languages: None
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 3d6+4, type: piercing}
  reach: 5
kind: Huge Beast (Dinosaur), Unaligned
```
