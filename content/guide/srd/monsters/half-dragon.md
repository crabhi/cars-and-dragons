---
title: Half-Dragon
type: monster
summary: 'Medium Dragon, Neutral. CR 5, AC 18, HP 105. Attacks: Claw +7.'
---
### Traits
**Draconic Origin.** The half-dragon is related to a type of dragon associated with one of the following damage types (GM’s choice): Acid, Cold, Fire, Lightning, or Poison. This choice affects other aspects of the stat block.

### Actions
**Multiattack.** The half-dragon makes two Claw attacks.
**Claw.** Melee Attack Roll: +7, reach 10 ft. Hit: 6 (1d4 + 4) Slashing damage plus 7 (2d6) damage of the type chosen for the Draconic Origin trait.
**Dragon’s Breath (Recharge 5–6).** Dexterity Saving Throw: DC 14, each creature in a 30-foot Cone. Failure: 28 (8d6) damage of the type chosen for the Draconic Origin trait. Success: Half damage.

### Bonus Actions
**Leap.** The half-dragon jumps up to 30 feet by spending 10 feet of movement.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 5}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 15, mod: 2, save: 5}
  cha: {score: 14, mod: 2, save: 2}
ac: 18
initiative: 5
hp: 105
max_hp: 105
hp_dice: 14d8+42
speed: 40 ft.
skills: Athletics +7, Perception +5, Stealth +5
resistances: Damage type chosen for the Draconic Origin trait below
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 15
languages: Common, Draconic
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Claw
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d4+4, type: slashing}
  reach: 10
save_actions:
- name: Dragon’s Breath (Recharge 5–6)
  ability: dex
  dc: 14
  damage: []
  half_on_save: true
kind: Medium Dragon, Neutral
```
