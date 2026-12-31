---
title: Clay Golem
type: monster
summary: 'Large Construct, Unaligned. CR 9, AC 14, HP 123. Attacks: Slam +9.'
---
### Traits
**Acid Absorption.** Whenever the golem is subjected to Acid damage, it takes no damage and instead regains a number of Hit Points equal to the Acid damage dealt.
**Berserk.** Whenever the golem starts its turn Bloodied, roll 1d6. On a 6, the golem goes berserk. On each of its turns while berserk, the golem attacks the nearest creature it can see. If no creature is near enough to move to and attack, the golem attacks an object. Once the golem goes berserk, it continues to be berserk until it is destroyed or it is no longer Bloodied.
**Immutable Form.** The golem can’t shape-shift.
**Magic Resistance.** The golem has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The golem makes two Slam attacks, or it makes three Slam attacks if it used Hasten this turn.
**Slam.** Melee Attack Roll: +9, reach 5 ft. Hit: 10 (1d10 + 5) Bludgeoning damage plus 6 (1d12) Acid damage, and the target’s Hit Point maximum decreases by an amount equal to the Acid damage taken.

### Bonus Actions
**Hasten (Recharge 5–6).** The golem takes the Dash and Disengage actions.

```yaml stats
abilities:
  str: {score: 20, mod: 5, save: 5}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 1, mod: -5, save: -5}
ac: 14
initiative: 3
hp: 123
max_hp: 123
hp_dice: 13d10+52
speed: 30 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Acid, Poison, Psychic; Charmed, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Darkvision 60 ft.; Passive Perception 9
languages: Common plus one other language
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Slam
  kind: melee
  bonus: 9
  damage:
  - {dice: 1d10+5, type: bludgeoning}
  - {dice: 1d12, type: acid}
  reach: 5
kind: Large Construct, Unaligned
```
