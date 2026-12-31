---
title: Steam Mephit
type: monster
summary: 'Small Elemental, Neutral Evil. CR 1/4, AC 10, HP 17. Attacks: Claw +2.'
---
### Traits
**Blurred Form.** Attack rolls against the mephit are made with Disadvantage unless the mephit has the Incapacitated condition.
**Death Burst.** The mephit explodes when it dies. Dexterity Saving Throw: DC 10, each creature in a 5-foot Emanation originating from the mephit. Failure: 5 (2d4) Fire damage. Success: Half damage.

### Actions
**Claw.** Melee Attack Roll: +2, reach 5 ft. Hit: 2 (1d4) Slashing damage plus 2 (1d4) Fire damage.
**Steam Breath (Recharge 6).** Constitution Saving Throw: DC 10, each creature in a 15-foot Cone. Failure: 5 (2d4) Fire damage, and the target’s Speed decreases by 10 feet until the end of the mephit’s next turn. Success: Half damage only. Failure or Success: Being underwater doesn’t grant Resistance to this Fire damage.

```yaml stats
abilities:
  str: {score: 5, mod: -3, save: -3}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 12, mod: 1, save: 1}
ac: 10
initiative: 0
hp: 17
max_hp: 17
hp_dice: 5d6
speed: 30 ft., Fly 30 ft.
skills: Stealth +2
immunities: Fire, Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Aquan, Ignan)
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d4, type: slashing}
  - {dice: 1d4, type: fire}
  reach: 5
save_actions:
- name: Steam Breath (Recharge 6)
  ability: con
  dc: 10
  damage:
  - {dice: 2d4, type: fire}
  half_on_save: true
kind: Small Elemental, Neutral Evil
```
