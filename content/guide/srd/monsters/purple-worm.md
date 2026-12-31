---
title: Purple Worm
type: monster
summary: 'Gargantuan Monstrosity, Unaligned. CR 15, AC 18, HP 247. Attacks: Bite +14, Tail Stinger +14.'
---
### Traits
**Tunneler.** The worm can burrow through solid rock at half its Burrow Speed and leaves a 10-foot-diameter tunnel in its wake.

### Actions
**Multiattack.** The worm makes one Bite attack and one Tail Stinger attack.
**Bite.** Melee Attack Roll: +14, reach 10 ft. Hit: 22 (3d8 + 9) Piercing damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 19), and it has the Restrained condition until the grapple ends.
**Tail Stinger.** Melee Attack Roll: +14, reach 10 ft. Hit: 16 (2d6 + 9) Piercing damage plus 35 (10d6) Poison damage.

### Bonus Actions
**Swallow.** Strength Saving Throw: DC 19, one Large or smaller creature Grappled by the worm (it can have up to three creatures swallowed at a time). Failure: The target is swallowed by the worm, and the Grappled condition ends. A swallowed creature has the Blinded and Restrained conditions, has Total Cover against attacks and other effects outside the worm, and takes 17 (5d6) Acid damage at the start of each of the worm’s turns. If the worm takes 30 damage or more on a single turn from a creature inside it, the worm must succeed on a DC 21 Constitution saving throw at the end of that turn or regurgitate all swallowed creatures, each of which falls in a space within 5 feet of the worm and has the Prone condition. If the worm dies, any swallowed creature no longer has the Restrained condition and can escape from the corpse using 20 feet of movement, exiting Prone.

```yaml stats
abilities:
  str: {score: 28, mod: 9, save: 9}
  dex: {score: 7, mod: -2, save: -2}
  con: {score: 22, mod: 6, save: 11}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 8, mod: -1, save: 4}
  cha: {score: 4, mod: -3, save: -3}
ac: 18
initiative: 3
hp: 247
max_hp: 247
hp_dice: 15d20+90
speed: 50 ft., Burrow 50 ft.
senses: Blindsight 30 ft., Tremorsense 60 ft.; Passive Perception 9
languages: None
cr: 15
xp: 13000
proficiency: 5
attacks:
- name: Bite
  kind: melee
  bonus: 14
  damage:
  - {dice: 3d8+9, type: piercing}
  reach: 10
- name: Tail Stinger
  kind: melee
  bonus: 14
  damage:
  - {dice: 2d6+9, type: piercing}
  - {dice: 10d6, type: poison}
  reach: 10
save_actions:
- name: Swallow
  ability: str
  dc: 19
  damage:
  - {dice: 5d6, type: acid}
  half_on_save: false
kind: Gargantuan Monstrosity, Unaligned
```
