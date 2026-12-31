---
title: Young Green Dragon
type: monster
summary: 'Large Dragon (Chromatic), Lawful Evil. CR 8, AC 18, HP 136. Attacks: Rend +7.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes three Rend attacks.
**Rend.** Melee Attack Roll: +7, reach 10 ft. Hit: 11 (2d6 + 4) Slashing damage plus 7 (2d6) Poison damage.
**Poison Breath (Recharge 5–6).** Constitution Saving Throw: DC 14, each creature in a 30-foot Cone. Failure: 42 (12d6) Poison damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 12, mod: 1, save: 4}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 13, mod: 1, save: 4}
  cha: {score: 15, mod: 2, save: 2}
ac: 18
initiative: 4
hp: 136
max_hp: 136
hp_dice: 16d10+48
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Deception +5, Perception +7, Stealth +4
immunities: Poison; Poisoned
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 17
languages: Common, Draconic
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: slashing}
  - {dice: 2d6, type: poison}
  reach: 10
save_actions:
- name: Poison Breath (Recharge 5–6)
  ability: con
  dc: 14
  damage:
  - {dice: 12d6, type: poison}
  half_on_save: true
kind: Large Dragon (Chromatic), Lawful Evil
```
