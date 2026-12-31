---
title: Black Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Chromatic), Chaotic Evil. CR 2, AC 17, HP 33. Attacks: Rend +4.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Slashing damage plus 2 (1d4) Acid damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 11, each creature in a 15-foot-long, 5-footwide Line. Failure: 22 (5d8) Acid damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 4}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 13, mod: 1, save: 1}
ac: 17
initiative: 4
hp: 33
max_hp: 33
hp_dice: 6d8+6
speed: 30 ft., Fly 60 ft., Swim 30 ft.
skills: Perception +4, Stealth +4
immunities: Acid
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: slashing}
  - {dice: 1d4, type: acid}
  reach: 5
save_actions:
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 11
  damage:
  - {dice: 5d8, type: acid}
  half_on_save: true
kind: Medium Dragon (Chromatic), Chaotic Evil
```
