---
title: Hunter Shark
type: monster
summary: 'Large Beast, Unaligned. CR 2, AC 12, HP 45. Attacks: Bite +6.'
---
### Traits
**Water Breathing.** The shark can breathe only underwater.

### Actions
**Bite.** Melee Attack Roll: +6 (with Advantage if the target doesn’t have all its Hit Points), reach 5 ft. Hit: 14 (3d6 + 4) Piercing damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 12
initiative: 2
hp: 45
max_hp: 45
hp_dice: 6d10+12
speed: 5 ft., Swim 40 ft.
skills: Perception +2
senses: Blindsight 60 ft.; Passive Perception 12
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 3d6+4, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
