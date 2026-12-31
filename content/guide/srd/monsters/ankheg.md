---
title: Ankheg
type: monster
summary: 'Large Monstrosity, Unaligned. CR 2, AC 14, HP 45. Attacks: Bite +5.'
---
### Traits
**Tunneler.** The ankheg can burrow through solid rock at half its Burrow Speed and leaves a 10-foot-diameter tunnel in its wake.

### Actions
**Bite.** Melee Attack Roll: +5 (with Advantage if the target is Grappled by the ankheg), reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage plus 3 (1d6) Acid damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 13).
**Acid Spray (Recharge 6).** Dexterity Saving Throw: DC 12, each creature in a 30-foot-long, 5-foot-wide Line. Failure: 14 (4d6) Acid damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 14
initiative: 0
hp: 45
max_hp: 45
hp_dice: 6d10+12
speed: 30 ft., Burrow 10 ft.
senses: Darkvision 60 ft., Tremorsense 60 ft.; Passive Perception 11
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: slashing}
  - {dice: 1d6, type: acid}
  reach: 5
save_actions:
- name: Acid Spray (Recharge 6)
  ability: dex
  dc: 12
  damage:
  - {dice: 4d6, type: acid}
  half_on_save: true
kind: Large Monstrosity, Unaligned
```
