---
title: Giant Fire Beetle
type: monster
summary: 'Small Beast, Unaligned. CR 0, AC 13, HP 4. Attacks: Bite +1.'
---
### Traits
**Illumination.** The beetle sheds Bright Light in a 10-foot radius and Dim Light for an additional 10 feet.

### Actions
**Bite.** Melee Attack Roll: +1, reach 5 ft. Hit: 1 Fire damage.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 3, mod: -4, save: -4}
ac: 13
initiative: 0
hp: 4
max_hp: 4
hp_dice: 1d6+1
speed: 30 ft., Climb 30 ft.
resistances: Fire
senses: Blindsight 30 ft.; Passive Perception 8
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 1
  damage:
  - {dice: '1', type: fire}
  reach: 5
kind: Small Beast, Unaligned
```
