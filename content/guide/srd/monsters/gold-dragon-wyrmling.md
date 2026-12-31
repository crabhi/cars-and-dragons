---
title: Gold Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Metallic), Lawful Good. CR None, AC 17, HP 60. Attacks: Rend +6.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +6, reach 5 ft. Hit: 9 (1d10 + 4) Slashing damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 13, each creature in a 15-foot Cone. Failure: 22 (4d10) Fire damage. Success: Half damage.
**Weakening Breath.** Strength Saving Throw: DC 13, each creature that isn’t currently affected by this breath in a 15-foot Cone. Failure: The target has Disadvantage on Strength-based D20 Tests and subtracts 2 (1d4) from its damage rolls. It repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 4}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 16, mod: 3, save: 3}
ac: 17
initiative: 4
hp: 60
max_hp: 60
hp_dice: 8d8+24
speed: 30 ft., Fly 60 ft., Swim 30 ft.
skills: Perception +4, Stealth +4
immunities: Fire
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
attacks:
- name: Rend
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+4, type: slashing}
  reach: 5
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 13
  damage:
  - {dice: 4d10, type: fire}
  half_on_save: true
- name: Weakening Breath
  ability: str
  dc: 13
  damage: []
  half_on_save: false
kind: Medium Dragon (Metallic), Lawful Good
```
