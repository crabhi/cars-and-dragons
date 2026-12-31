---
title: Giant Crab
type: monster
summary: 'Medium Beast, Unaligned. CR 1/8, AC 15, HP 13. Attacks: Claw +3.'
---
### Traits
**Amphibious.** The crab can breathe air and water.

### Actions
**Claw.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Bludgeoning damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 11) from one of two claws.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 9, mod: -1, save: -1}
  cha: {score: 3, mod: -4, save: -4}
ac: 15
initiative: 1
hp: 13
max_hp: 13
hp_dice: 3d8
speed: 30 ft., Swim 30 ft.
skills: Stealth +3
senses: Blindsight 30 ft.; Passive Perception 9
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+1, type: bludgeoning}
  reach: 5
kind: Medium Beast, Unaligned
```
