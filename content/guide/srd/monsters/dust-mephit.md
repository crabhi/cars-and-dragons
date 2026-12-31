---
title: Dust Mephit
type: monster
summary: 'Small Elemental, Neutral Evil. CR 1/2, AC 12, HP 17. Attacks: Claw +4.'
---
### Traits
**Death Burst.** The mephit explodes when it dies. Dexterity Saving Throw: DC 10, each creature in a 5-foot Emanation originating from the mephit. Failure: 5 (2d4) Bludgeoning damage. Success: Half damage.

### Actions
**Claw.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Slashing damage.
**Blinding Breath (Recharge 6).** Dexterity Saving Throw: DC 10, each creature in a 15-foot Cone. Failure: The target has the Blinded condition until the end of the mephit’s next turn.
**Sleep (1/Day).** The mephit casts the Sleep spell, requiring no spell components and using Charisma as the spellcasting ability (spell save DC 10).

```yaml stats
abilities:
  str: {score: 5, mod: -3, save: -3}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 9, mod: -1, save: -1}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 12
initiative: 2
hp: 17
max_hp: 17
hp_dice: 5d6
speed: 30 ft., Fly 30 ft.
skills: Perception +2, Stealth +4
vulnerabilities: Fire
immunities: Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 12
languages: Primordial (Auran, Terran)
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: slashing}
  reach: 5
save_actions:
- name: Blinding Breath (Recharge 6)
  ability: dex
  dc: 10
  damage: []
  half_on_save: false
kind: Small Elemental, Neutral Evil
```
