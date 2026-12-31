---
title: Priest
type: monster
summary: 'Medium or Small Humanoid (Cleric), Neutral. CR 2, AC 13, HP 38. Attacks: Mace +5, Radiant Flame +5.'
---
### Actions
**Multiattack.** The priest makes two attacks, using Mace or Radiant Flame in any combination.
**Mace.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Bludgeoning damage plus 5 (2d4) Radiant damage.
**Radiant Flame.** Ranged Attack Roll: +5, range 60 ft. Hit: 11 (2d10) Radiant damage.
**Spellcasting.** The priest casts one of the following spells, using Wisdom as the spellcasting ability (spell save DC 13):
**At Will:** Light, Thaumaturgy
**1/Day:** Spirit Guardians

### Bonus Actions
**Divine Aid (3/Day).** The priest casts Bless, Dispel Magic, Healing Word, or Lesser Restoration, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 13, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 13, mod: 1, save: 1}
ac: 13
initiative: 0
hp: 38
max_hp: 38
hp_dice: 7d8+7
speed: 30 ft.
skills: Medicine +7, Perception +5, Religion +5
gear: Chain Shirt, Holy Symbol, Mace
senses: Passive Perception 15
languages: Common plus one other language
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Mace
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: bludgeoning}
  - {dice: 2d4, type: radiant}
  reach: 5
- name: Radiant Flame
  kind: ranged
  bonus: 5
  damage:
  - {dice: 2d10, type: radiant}
  range: [60, 60]
kind: Medium or Small Humanoid (Cleric), Neutral
```
