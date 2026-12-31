---
title: Young Blue Dragon
type: monster
summary: 'Large Dragon (Chromatic), Lawful Evil. CR 9, AC 18, HP 152. Attacks: Rend +9.'
---
### Actions
**Multiattack.** The dragon makes three Rend attacks.
**Rend.** Melee Attack Roll: +9, reach 10 ft. Hit: 12 (2d6 + 5) Slashing damage plus 5 (1d10) Lightning damage.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 16, each creature in a 60-foot-long, 5-footwide Line. Failure: 55 (10d10) Lightning damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 10, mod: 0, save: 4}
  con: {score: 19, mod: 4, save: 4}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 13, mod: 1, save: 5}
  cha: {score: 17, mod: 3, save: 3}
ac: 18
initiative: 4
hp: 152
max_hp: 152
hp_dice: 16d10+64
speed: 40 ft., Burrow 20 ft., Fly 80 ft.
skills: Perception +9, Stealth +4
immunities: Lightning
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 19
languages: Common, Draconic
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Rend
  kind: melee
  bonus: 9
  damage:
  - {dice: 2d6+5, type: slashing}
  - {dice: 1d10, type: lightning}
  reach: 10
save_actions:
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 16
  damage:
  - {dice: 10d10, type: lightning}
  half_on_save: true
kind: Large Dragon (Chromatic), Lawful Evil
```
