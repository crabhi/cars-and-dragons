---
title: Air Elemental
type: monster
summary: 'Large Elemental, Neutral. CR 5, AC 15, HP 90. Attacks: Thunderous Slam +8.'
---
### Traits
**Air Form.** The elemental can enter a creature’s space and stop there. It can move through a space as narrow as 1 inch without expending extra movement to do so.

### Actions
**Multiattack.** The elemental makes two Thunderous Slam attacks.
**Thunderous Slam.** Melee Attack Roll: +8, reach 10 ft. Hit: 14 (2d8 + 5) Thunder damage.
**Whirlwind (Recharge 4–6).** Strength Saving Throw: DC 13, one Medium or smaller creature in the elemental’s space. Failure: 24 (4d10 + 2) Thunder damage, and the target is pushed up to 20 feet straight away from the elemental and has the Prone condition. Success: Half damage only.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 20, mod: 5, save: 5}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 15
initiative: 5
hp: 90
max_hp: 90
hp_dice: 12d10+24
speed: 10 ft., Fly 90 ft. (hover)
resistances: Bludgeoning, Lightning, Piercing, Slashing
immunities: Poison, Thunder; Exhaustion, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Auran)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Thunderous Slam
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d8+5, type: thunder}
  reach: 10
save_actions:
- name: Whirlwind (Recharge 4–6)
  ability: str
  dc: 13
  damage:
  - {dice: 4d10+2, type: thunder}
  half_on_save: true
kind: Large Elemental, Neutral
```
