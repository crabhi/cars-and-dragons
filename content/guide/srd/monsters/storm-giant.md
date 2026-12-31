---
title: Storm Giant
type: monster
summary: 'Huge Giant, Chaotic Good. CR 13, AC 16, HP 230. Attacks: Storm Sword +14, Thunderbolt +14.'
---
### Traits
**Amphibious.** The giant can breathe air and water.

### Actions
**Multiattack.** The giant makes two attacks, using Storm Sword or Thunderbolt in any combination.
**Storm Sword.** Melee Attack Roll: +14, reach 10 ft. Hit: 23 (4d6 + 9) Slashing damage plus 13 (3d8) Lightning damage.
**Thunderbolt.** Ranged Attack Roll: +14, range 500 ft. Hit: 22 (2d12 + 9) Lightning damage, and the target has the Blinded and Deafened conditions until the start of the giant’s next turn.
**Lightning Storm (Recharge 5–6).** Dexterity Saving Throw: DC 18, each creature in a 10-foot-radius, 40-foot-high Cylinder originating from a point the giant can see within 500 feet. Failure: 55 (10d10) Lightning damage. Success: Half damage.
**Spellcasting.** The giant casts one of the following spells, requiring no Material components and using Wisdom as the spellcasting ability (spell save DC 18):
**At Will:** Detect Magic, Light
**1/Day:** Control Weather

```yaml stats
abilities:
  str: {score: 29, mod: 9, save: 14}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 20, mod: 5, save: 10}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 20, mod: 5, save: 10}
  cha: {score: 18, mod: 4, save: 9}
ac: 16
initiative: 7
hp: 230
max_hp: 230
hp_dice: 20d12+100
speed: 50 ft., Fly 25 ft. (hover), Swim 50 ft.
skills: Arcana +8, Athletics +14, History +8, Perception +10
resistances: Cold
immunities: Lightning, Thunder
senses: Darkvision 120 ft., Truesight 30 ft.; Passive Perception 20
languages: Common, Giant
cr: 13
xp: 10000
proficiency: 5
attacks:
- name: Storm Sword
  kind: melee
  bonus: 14
  damage:
  - {dice: 4d6+9, type: slashing}
  - {dice: 3d8, type: lightning}
  reach: 10
- name: Thunderbolt
  kind: ranged
  bonus: 14
  damage:
  - {dice: 2d12+9, type: lightning}
  range: [500, 500]
save_actions:
- name: Lightning Storm (Recharge 5–6)
  ability: dex
  dc: 18
  damage:
  - {dice: 10d10, type: lightning}
  half_on_save: true
kind: Huge Giant, Chaotic Good
```
