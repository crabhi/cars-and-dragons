---
title: Giant Centipede
type: monster
summary: 'Small Beast, Unaligned. CR 1/4, AC 14, HP 9. Attacks: Bite +4.'
---
### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Piercing damage, and the target has the Poisoned condition until the start of the centipede’s next turn.

```yaml stats
abilities:
  str: {score: 5, mod: -3, save: -3}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 3, mod: -4, save: -4}
ac: 14
initiative: 2
hp: 9
max_hp: 9
hp_dice: 2d6+2
speed: 30 ft., Climb 30 ft.
senses: Blindsight 30 ft.; Passive Perception 8
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: piercing}
  reach: 5
kind: Small Beast, Unaligned
```
