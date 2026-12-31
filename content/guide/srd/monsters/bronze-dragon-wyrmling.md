---
title: Bronze Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Metallic), Lawful Good. CR 2, AC 15, HP 39. Attacks: Rend +5.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 8 (1d10 + 3) Slashing damage.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 12, each creature in a 40-foot-long, 5-footwide Line. Failure: 16 (3d10) Lightning damage. Success: Half damage.
**Repulsion Breath.** Strength Saving Throw: DC 12, each creature in a 30-foot Cone. Failure: The target is pushed up to 30 feet straight away from the dragon and has the Prone condition.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 15, mod: 2, save: 2}
ac: 15
initiative: 2
hp: 39
max_hp: 39
hp_dice: 6d8+12
speed: 30 ft., Fly 60 ft., Swim 30 ft.
skills: Perception +4, Stealth +2
immunities: Lightning
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d10+3, type: slashing}
  reach: 5
save_actions:
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 12
  damage:
  - {dice: 3d10, type: lightning}
  half_on_save: true
- name: Repulsion Breath
  ability: str
  dc: 12
  damage: []
  half_on_save: false
kind: Medium Dragon (Metallic), Lawful Good
```
