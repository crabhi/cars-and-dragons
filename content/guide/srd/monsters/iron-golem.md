---
title: Iron Golem
type: monster
summary: 'Large Construct, Unaligned. CR 16, AC 20, HP 252. Attacks: Bladed Arm +12, Fiery Bolt +10.'
---
### Traits
**Fire Absorption.** Whenever the golem is subjected to Fire damage, it regains a number of Hit Points equal to the Fire damage dealt.
**Immutable Form.** The golem can’t shape-shift.
**Magic Resistance.** The golem has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The golem makes two attacks, using Bladed Arm or Fiery Bolt in any combination.
**Bladed Arm.** Melee Attack Roll: +12, reach 10 ft. Hit: 20 (3d8 + 7) Slashing damage plus 10 (3d6) Fire damage.
**Fiery Bolt.** Ranged Attack Roll: +10, range 120 ft. Hit: 36 (8d8) Fire damage.
**Poison Breath (Recharge 6).** Constitution Saving Throw: DC 18, each creature in a 60-foot Cone. Failure: 55 (10d10) Poison damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 24, mod: 7, save: 7}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 20, mod: 5, save: 5}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 1, mod: -5, save: -5}
ac: 20
initiative: 9
hp: 252
max_hp: 252
hp_dice: 24d10+120
speed: 30 ft.
immunities: Fire, Poison, Psychic; Charmed, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Darkvision 120 ft.; Passive Perception 10
languages: Understands Common plus two other languages but can’t speak
cr: 16
xp: 15000
proficiency: 5
attacks:
- name: Bladed Arm
  kind: melee
  bonus: 12
  damage:
  - {dice: 3d8+7, type: slashing}
  - {dice: 3d6, type: fire}
  reach: 10
- name: Fiery Bolt
  kind: ranged
  bonus: 10
  damage:
  - {dice: 8d8, type: fire}
  range: [120, 120]
save_actions:
- name: Poison Breath (Recharge 6)
  ability: con
  dc: 18
  damage:
  - {dice: 10d10, type: poison}
  half_on_save: true
kind: Large Construct, Unaligned
```
