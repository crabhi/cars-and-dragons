---
title: Water Elemental
type: monster
summary: 'Large Elemental, Neutral. CR 5, AC 14, HP 114. Attacks: Slam +7.'
---
### Traits
**Freeze.** If the elemental takes Cold damage, its Speed decreases by 20 feet until the end of its next turn.
**Water Form.** The elemental can enter an enemy’s space and stop there. It can move through a space as narrow as 1 inch without expending extra movement to do so.

### Actions
**Multiattack.** The elemental makes two Slam attacks.
**Slam.** Melee Attack Roll: +7, reach 5 ft. Hit: 13 (2d8 + 4) Bludgeoning damage. If the target is a Medium or smaller creature, it has the Prone condition.
**Whelm (Recharge 4–6).** Strength Saving Throw: DC 15, each creature in the elemental’s space. Failure: 22 (4d8 + 4) Bludgeoning damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 14). Until the grapple ends, the target has the Restrained condition, is suffocating unless it can breathe water, and takes 9 (2d8) Bludgeoning damage at the start of each of the elemental’s turns. The elemental can grapple one Large creature or up to two Medium or smaller creatures at a time with Whelm. As an action, a creature within 5 feet of the elemental can pull a creature out of it by succeeding on a DC 14 Strength (Athletics) check. Success: Half damage only.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 8, mod: -1, save: -1}
ac: 14
initiative: 2
hp: 114
max_hp: 114
hp_dice: 12d10+48
speed: 30 ft., Swim 90 ft.
resistances: Acid, Fire
immunities: Poison; Exhaustion, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Aquan)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Slam
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+4, type: bludgeoning}
  reach: 5
save_actions:
- name: Whelm (Recharge 4–6)
  ability: str
  dc: 15
  damage:
  - {dice: 4d8+4, type: bludgeoning}
  - {dice: 2d8, type: bludgeoning}
  half_on_save: true
kind: Large Elemental, Neutral
```
