---
title: Green Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Chromatic), Lawful Evil. CR 2, AC 17, HP 38. Attacks: Rend +4.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (1d10 + 2) Slashing damage plus 3 (1d6) Poison damage.
**Poison Breath (Recharge 5–6).** Constitution Saving Throw: DC 11, each creature in a 15-foot Cone. Failure: 21 (6d6) Poison damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 13, mod: 1, save: 1}
ac: 17
initiative: 3
hp: 38
max_hp: 38
hp_dice: 7d8+7
speed: 30 ft., Fly 60 ft., Swim 30 ft.
skills: Perception +4, Stealth +3
immunities: Poison; Poisoned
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
  - {dice: 1d10+2, type: slashing}
  - {dice: 1d6, type: poison}
  reach: 5
save_actions:
- name: Poison Breath (Recharge 5–6)
  ability: con
  dc: 11
  damage:
  - {dice: 6d6, type: poison}
  half_on_save: true
kind: Medium Dragon (Chromatic), Lawful Evil
```
