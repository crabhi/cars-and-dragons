---
title: Druid
type: monster
summary: 'Medium or Small Humanoid (Druid), Neutral. CR 2, AC 13, HP 44. Attacks: Vine Staff +5, Verdant Wisp +5.'
---
### Actions
**Multiattack.** The druid makes two attacks, using Vine Staff or Verdant Wisp in any combination.
**Vine Staff.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Bludgeoning damage plus 2 (1d4) Poison damage.
**Verdant Wisp.** Ranged Attack Roll: +5, range 90 ft. Hit: 10 (3d6) Radiant damage.
**Spellcasting.** The druid casts one of the following spells, using Wisdom as the spellcasting ability (spell save DC 13):
**At Will:** Druidcraft, Speak with Animals
**2/Day Each:** Entangle, Thunderwave
**1/Day Each:** Animal Messenger, Longstrider, Moonbeam

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 11, mod: 0, save: 0}
ac: 13
initiative: 1
hp: 44
max_hp: 44
hp_dice: 8d8+8
speed: 30 ft.
skills: Medicine +5, Nature +3, Perception +5
gear: Studded Leather Armor
senses: Passive Perception 15
languages: Common, Druidic, Sylvan
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Vine Staff
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: bludgeoning}
  - {dice: 1d4, type: poison}
  reach: 5
- name: Verdant Wisp
  kind: ranged
  bonus: 5
  damage:
  - {dice: 3d6, type: radiant}
  range: [90, 90]
kind: Medium or Small Humanoid (Druid), Neutral
```
