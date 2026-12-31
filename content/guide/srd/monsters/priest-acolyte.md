---
title: Priest Acolyte
type: monster
summary: 'Medium or Small Humanoid (Cleric), Neutral. CR 1/4, AC 13, HP 11. Attacks: Mace +4, Radiant Flame +4.'
---
### Actions
**Mace.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Bludgeoning damage plus 2 (1d4) Radiant damage.
**Radiant Flame.** Ranged Attack Roll: +4, range 60 ft. Hit: 7 (2d6) Radiant damage.
**Spellcasting.** The priest casts one of the following spells, using Wisdom as the spellcasting ability:
**At Will:** Light, Thaumaturgy

### Bonus Actions
**Divine Aid (1/Day).** The priest casts Bless, Healing Word, or Sanctuary, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 11, mod: 0, save: 0}
ac: 13
initiative: 0
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 30 ft.
skills: Medicine +4, Religion +2
gear: Chain Shirt, Holy Symbol, Mace
senses: Passive Perception 12
languages: Common
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Mace
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: bludgeoning}
  - {dice: 1d4, type: radiant}
  reach: 5
- name: Radiant Flame
  kind: ranged
  bonus: 4
  damage:
  - {dice: 2d6, type: radiant}
  range: [60, 60]
kind: Medium or Small Humanoid (Cleric), Neutral
```
