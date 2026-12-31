---
title: Young Black Dragon
type: monster
summary: 'Large Dragon (Chromatic), Chaotic Evil. CR 7, AC 18, HP 127. Attacks: Rend +7.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes three Rend attacks.
**Rend.** Melee Attack Roll: +7, reach 10 ft. Hit: 9 (2d4 + 4) Slashing damage plus 3 (1d6) Acid damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 14, each creature in a 30-foot-long, 5-footwide Line. Failure: 49 (14d6) Acid damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 5}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 11, mod: 0, save: 3}
  cha: {score: 15, mod: 2, save: 2}
ac: 18
initiative: 5
hp: 127
max_hp: 127
hp_dice: 15d10+45
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Perception +6, Stealth +5
immunities: Acid
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 16
languages: Common, Draconic
cr: 7
xp: 2900
proficiency: 3
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d4+4, type: slashing}
  - {dice: 1d6, type: acid}
  reach: 10
save_actions:
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 14
  damage:
  - {dice: 14d6, type: acid}
  half_on_save: true
kind: Large Dragon (Chromatic), Chaotic Evil
```
