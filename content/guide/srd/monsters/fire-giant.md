---
title: Fire Giant
type: monster
summary: 'Huge Giant, Lawful Evil. CR 9, AC 18, HP 162. Attacks: Flame Sword +11, Hammer Throw +11.'
---
### Actions
**Multiattack.** The giant makes two attacks, using Flame Sword or Hammer Throw in any combination.
**Flame Sword.** Melee Attack Roll: +11, reach 10 ft. Hit: 21 (4d6 + 7) Slashing damage plus 10 (3d6) Fire damage.
**Hammer Throw.** Ranged Attack Roll: +11, range 60/240 ft. Hit: 23 (3d10 + 7) Bludgeoning damage plus 4 (1d8) Fire damage, and the target is pushed up to 15 feet straight away from the giant and has Disadvantage on the next attack roll it makes before the end of its next turn.

```yaml stats
abilities:
  str: {score: 25, mod: 7, save: 7}
  dex: {score: 9, mod: -1, save: 3}
  con: {score: 23, mod: 6, save: 10}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 13, mod: 1, save: 5}
ac: 18
initiative: 3
hp: 162
max_hp: 162
hp_dice: 13d12+78
speed: 30 ft.
skills: Athletics +11, Perception +6
immunities: Fire
senses: Passive Perception 16
languages: Giant
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Flame Sword
  kind: melee
  bonus: 11
  damage:
  - {dice: 4d6+7, type: slashing}
  - {dice: 3d6, type: fire}
  reach: 10
- name: Hammer Throw
  kind: ranged
  bonus: 11
  damage:
  - {dice: 3d10+7, type: bludgeoning}
  - {dice: 1d8, type: fire}
  range: [60, 240]
kind: Huge Giant, Lawful Evil
```
