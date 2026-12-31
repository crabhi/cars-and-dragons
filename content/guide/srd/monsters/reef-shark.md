---
title: Reef Shark
type: monster
summary: 'Medium Beast, Unaligned. CR 1/2, AC 12, HP 22. Attacks: Bite +4.'
---
### Traits
**Pack Tactics.** The shark has Advantage on an attack roll against a creature if at least one of the shark’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.
**Water Breathing.** The shark can breathe only underwater.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (2d4 + 2) Piercing damage.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 12
initiative: 2
hp: 22
max_hp: 22
hp_dice: 4d8+4
speed: 5 ft., Swim 30 ft.
skills: Perception +2
senses: Blindsight 30 ft.; Passive Perception 12
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d4+2, type: piercing}
  reach: 5
kind: Medium Beast, Unaligned
```
