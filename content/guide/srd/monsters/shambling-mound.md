---
title: Shambling Mound
type: monster
summary: 'Large Plant, Unaligned. CR 5, AC 15, HP 110. Attacks: Charged Tendril +7.'
---
### Traits
**Lightning Absorption** . Whenever the shambling mound is subjected to Lightning damage, it regains a number of Hit Points equal to the Lightning damage dealt.

### Actions
**Multiattack.** The shambling mound makes three Charged Tendril attacks. It can replace one attack with a use of Engulf.
**Charged Tendril.** Melee Attack Roll: +7, reach 10 ft. Hit: 7 (1d6 + 4) Bludgeoning damage plus 5 (2d4) Lightning damage. If the target is a Medium or smaller creature, the shambling mound pulls the target 5 feet straight toward itself.
**Engulf.** Strength Saving Throw: DC 15, one Medium or smaller creature within 5 feet. Failure: The target is pulled into the shambling mound’s space and has the Grappled condition (escape DC 14). Until the grapple ends, the target has the Blinded and Restrained conditions, and it takes 10 (3d6) Lightning damage at the start of each of its turns. When the shambling mound moves, the Grappled target moves with it, costing it no extra movement. The shambling mound can have only one creature Grappled by this action at a time.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 15
initiative: -1
hp: 110
max_hp: 110
hp_dice: 13d10+39
speed: 30 ft., Swim 20 ft.
skills: Stealth +3
resistances: Cold, Fire
immunities: Lightning; Deafened, Exhaustion
senses: Blindsight 60 ft.; Passive Perception 10
languages: None
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Charged Tendril
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d6+4, type: bludgeoning}
  - {dice: 2d4, type: lightning}
  reach: 10
save_actions:
- name: Engulf
  ability: str
  dc: 15
  damage:
  - {dice: 3d6, type: lightning}
  half_on_save: false
kind: Large Plant, Unaligned
```
