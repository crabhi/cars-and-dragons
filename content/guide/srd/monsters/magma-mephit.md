---
title: Magma Mephit
type: monster
summary: 'Small Elemental, Neutral Evil. CR 1/2, AC 11, HP 18. Attacks: Claw +3.'
---
### Traits
**Death Burst.** The mephit explodes when it dies. Dexterity Saving Throw: DC 11, each creature in a 5-foot Emanation originating from the mephit. Failure: 7 (2d6) Fire damage. Success: Half damage.

### Actions
**Claw.** Melee Attack Roll: +3, reach 5 ft. Hit: 3 (1d4 + 1) Slashing damage plus 3 (1d6) Fire damage.
**Fire Breath (Recharge 6).** Dexterity Saving Throw: DC 11, each creature in a 15-foot Cone. Failure: 7 (2d6) Fire damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 11
initiative: 1
hp: 18
max_hp: 18
hp_dice: 4d6+4
speed: 30 ft., Fly 30 ft.
skills: Stealth +3
vulnerabilities: Cold
immunities: Fire, Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Ignan, Terran)
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d4+1, type: slashing}
  - {dice: 1d6, type: fire}
  reach: 5
save_actions:
- name: Fire Breath (Recharge 6)
  ability: dex
  dc: 11
  damage:
  - {dice: 2d6, type: fire}
  half_on_save: true
kind: Small Elemental, Neutral Evil
```
