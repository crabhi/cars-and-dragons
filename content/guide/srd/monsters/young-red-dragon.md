---
title: Young Red Dragon
type: monster
summary: 'Large Dragon (Chromatic), Chaotic Evil. CR 10, AC 18, HP 178. Attacks: Rend +10.'
---
### Actions
**Multiattack.** The dragon makes three Rend attacks.
**Rend.** Melee Attack Roll: +10, reach 10 ft. Hit: 13 (2d6 + 6) Slashing damage plus 3 (1d6) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 17, each creature in a 30-foot Cone. Failure: 56 (16d6) Fire damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 10, mod: 0, save: 4}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 11, mod: 0, save: 4}
  cha: {score: 19, mod: 4, save: 4}
ac: 18
initiative: 4
hp: 178
max_hp: 178
hp_dice: 17d10+85
speed: 40 ft., Climb 40 ft., Fly 80 ft.
skills: Perception +8, Stealth +4
immunities: Fire
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 18
languages: Common, Draconic
cr: 10
xp: 5900
proficiency: 4
attacks:
- name: Rend
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d6+6, type: slashing}
  - {dice: 1d6, type: fire}
  reach: 10
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 17
  damage:
  - {dice: 16d6, type: fire}
  half_on_save: true
kind: Large Dragon (Chromatic), Chaotic Evil
```
