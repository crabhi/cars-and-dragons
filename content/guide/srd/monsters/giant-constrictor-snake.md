---
title: Giant Constrictor Snake
type: monster
summary: 'Huge Beast, Unaligned. CR 2, AC 12, HP 60. Attacks: Bite +6.'
---
### Actions
**Multiattack.** The snake makes one Bite attack and uses Constrict.
**Bite.** Melee Attack Roll: +6, reach 10 ft. Hit: 11 (2d6 + 4) Piercing damage.
**Constrict.** Strength Saving Throw: DC 14, one Large or smaller creature the snake can see within 10 feet. Failure: 13 (2d8 + 4) Bludgeoning damage, and the target has the Grappled condition (escape DC 14).

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 12
initiative: 2
hp: 60
max_hp: 60
hp_dice: 8d12+8
speed: 30 ft., Swim 30 ft.
skills: Perception +2
senses: Blindsight 10 ft.; Passive Perception 12
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+4, type: piercing}
  reach: 10
save_actions:
- name: Constrict
  ability: str
  dc: 14
  damage:
  - {dice: 2d8+4, type: bludgeoning}
  half_on_save: false
kind: Huge Beast, Unaligned
```
