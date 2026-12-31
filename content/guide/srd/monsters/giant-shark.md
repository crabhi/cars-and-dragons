---
title: Giant Shark
type: monster
summary: 'Huge Beast, Unaligned. CR 5, AC 13, HP 92. Attacks: Bite +9.'
---
### Traits
**Water Breathing.** The shark can breathe only underwater.

### Actions
**Multiattack.** The shark makes two Bite attacks.
**Bite.** Melee Attack Roll: +9 (with Advantage if the target doesn’t have all its Hit Points), reach 5 ft. Hit: 22 (3d10 + 6) Piercing damage.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 13
initiative: 3
hp: 92
max_hp: 92
hp_dice: 8d12+40
speed: 5 ft., Swim 60 ft.
skills: Perception +3
senses: Blindsight 60 ft.; Passive Perception 13
languages: None
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 9
  damage:
  - {dice: 3d10+6, type: piercing}
  reach: 5
kind: Huge Beast, Unaligned
```
