---
title: Red Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Chromatic), Chaotic Evil. CR 4, AC 17, HP 75. Attacks: Rend +6.'
---
### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +6, reach 5 ft. Hit: 9 (1d10 + 4) Slashing damage plus 3 (1d6) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 13, each creature in a 15-foot Cone. Failure: 24 (7d6) Fire damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 2}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 15, mod: 2, save: 2}
ac: 17
initiative: 2
hp: 75
max_hp: 75
hp_dice: 10d8+30
speed: 30 ft., Climb 30 ft., Fly 60 ft.
skills: Perception +4, Stealth +2
immunities: Fire
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+4, type: slashing}
  - {dice: 1d6, type: fire}
  reach: 5
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 13
  damage:
  - {dice: 7d6, type: fire}
  half_on_save: true
kind: Medium Dragon (Chromatic), Chaotic Evil
```
