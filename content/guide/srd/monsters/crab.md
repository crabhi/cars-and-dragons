---
title: Crab
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 11, HP 3. Attacks: Claw +2.'
---
### Traits
**Amphibious.** The crab can breathe air and water.

### Actions
**Claw.** Melee Attack Roll: +2, reach 5 ft. Hit: 1 Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 2, mod: -4, save: -4}
ac: 11
initiative: 0
hp: 3
max_hp: 3
hp_dice: 1d4+1
speed: 20 ft., Swim 20 ft.
skills: Stealth +2
senses: Blindsight 30 ft.; Passive Perception 9
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 2
  damage:
  - {dice: '1', type: bludgeoning}
  reach: 5
kind: Tiny Beast, Unaligned
```
