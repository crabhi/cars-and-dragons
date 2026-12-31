---
title: Cloud Giant
type: monster
summary: 'Huge Giant, Neutral. CR 9, AC 14, HP 200. Attacks: Thunderous Mace +12, Thundercloud +12.'
---
### Actions
**Multiattack.** The giant makes two attacks, using Thunderous Mace or Thundercloud in any combination. It can replace one attack with a use of Spellcasting to cast Fog Cloud.
**Thunderous Mace.** Melee Attack Roll: +12, reach 10 ft. Hit: 21 (3d8 + 8) Bludgeoning damage plus 7 (2d6) Thunder damage.
**Thundercloud.** Ranged Attack Roll: +12, range 240 ft. Hit: 18 (3d6 + 8) Thunder damage, and the target has the Incapacitated condition until the end of its next turn.
**Spellcasting.** The giant casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 15):
**At Will:** Detect Magic, Fog Cloud, Light
**1/Day Each:** Control Weather, Gaseous Form, Telekinesis

### Bonus Actions
**Misty Step.** The giant casts the Misty Step spell, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 27, mod: 8, save: 8}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 22, mod: 6, save: 10}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 7}
  cha: {score: 16, mod: 3, save: 3}
ac: 14
initiative: 4
hp: 200
max_hp: 200
hp_dice: 16d12+96
speed: 40 ft., Fly 20 ft. (hover)
skills: Insight +7, Perception +11
senses: Passive Perception 21
languages: Common, Giant
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Thunderous Mace
  kind: melee
  bonus: 12
  damage:
  - {dice: 3d8+8, type: bludgeoning}
  - {dice: 2d6, type: thunder}
  reach: 10
- name: Thundercloud
  kind: ranged
  bonus: 12
  damage:
  - {dice: 3d6+8, type: thunder}
  range: [240, 240]
kind: Huge Giant, Neutral
```
