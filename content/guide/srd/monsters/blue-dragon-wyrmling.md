---
title: Blue Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Chromatic), Lawful Evil. CR 3, AC 17, HP 65. Attacks: Rend +5.'
---
### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 8 (1d10 + 3) Slashing damage plus 3 (1d6) Lightning damage.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 12, each creature in a 30-foot-long, 5-footwide Line. Failure: 21 (6d6) Lightning damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 15, mod: 2, save: 2}
ac: 17
initiative: 2
hp: 65
max_hp: 65
hp_dice: 10d8+20
speed: 30 ft., Burrow 15 ft., Fly 60 ft.
skills: Perception +4, Stealth +2
immunities: Lightning
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d10+3, type: slashing}
  - {dice: 1d6, type: lightning}
  reach: 5
save_actions:
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 12
  damage:
  - {dice: 6d6, type: lightning}
  half_on_save: true
kind: Medium Dragon (Chromatic), Lawful Evil
```
