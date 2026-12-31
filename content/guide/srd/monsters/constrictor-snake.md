---
title: Constrictor Snake
type: monster
summary: 'Large Beast, Unaligned. CR 1/4, AC 13, HP 13. Attacks: Bite +4.'
---
### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Piercing damage.
**Constrict.** Strength Saving Throw: DC 12, one Medium or smaller creature the snake can see within 5 feet. Failure: 7 (3d4) Bludgeoning damage, and the target has the Grappled condition (escape DC 12).

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 13
initiative: 2
hp: 13
max_hp: 13
hp_dice: 2d10+2
speed: 30 ft., Swim 30 ft.
skills: Perception +2, Stealth +4
senses: Blindsight 10 ft.; Passive Perception 12
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  reach: 5
save_actions:
- name: Constrict
  ability: str
  dc: 12
  damage:
  - {dice: 3d4, type: bludgeoning}
  half_on_save: false
kind: Large Beast, Unaligned
```
