---
title: Ice Mephit
type: monster
summary: 'Small Elemental, Neutral Evil. CR 1/2, AC 11, HP 21. Attacks: Claw +3.'
---
### Traits
**Death Burst.** The mephit explodes when it dies. Constitution Saving Throw: DC 10, each creature in a 5-foot Emanation originating from the mephit. Failure: 5 (2d4) Cold damage. Success: Half damage.

### Actions
**Claw.** Melee Attack Roll: +3, reach 5 ft. Hit: 3 (1d4 + 1) Slashing damage plus 2 (1d4) Cold damage.
**Fog Cloud (1/Day).** The mephit casts Fog Cloud, requiring no spell components and using Charisma as the spellcasting ability.
**Frost Breath (Recharge 6).** Constitution Saving Throw: DC 10, each creature in a 15-foot Cone. Failure: 7 (3d4) Cold damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 7, mod: -2, save: -2}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 9, mod: -1, save: -1}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 12, mod: 1, save: 1}
ac: 11
initiative: 1
hp: 21
max_hp: 21
hp_dice: 6d6
speed: 30 ft., Fly 30 ft.
skills: Perception +2, Stealth +3
vulnerabilities: Fire
immunities: Cold, Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 12
languages: Primordial (Aquan, Auran)
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d4+1, type: slashing}
  - {dice: 1d4, type: cold}
  reach: 5
save_actions:
- name: Frost Breath (Recharge 6)
  ability: con
  dc: 10
  damage:
  - {dice: 3d4, type: cold}
  half_on_save: true
kind: Small Elemental, Neutral Evil
```
