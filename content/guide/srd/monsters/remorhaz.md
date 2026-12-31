---
title: Remorhaz
type: monster
summary: 'Huge Monstrosity, Unaligned. CR 11, AC 17, HP 195. Attacks: Bite +11.'
---
### Traits
**Heat Aura.** At the end of each of the remorhaz’s turns, each creature in a 5-foot Emanation originating from the remorhaz takes 16 (3d10) Fire damage.

### Actions
**Bite.** Melee Attack Roll: +11, reach 10 ft. Hit: 18 (2d10 + 7) Piercing damage plus 14 (4d6) Fire damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 17), and it has the Restrained condition until the grapple ends.

### Bonus Actions
**Swallow.** Strength Saving Throw: DC 19, one Large or smaller creature Grappled by the remorhaz (it can have up to two creatures swallowed at a time). Failure: The target is swallowed by the remorhaz, and the Grappled condition ends. A swallowed creature has the Blinded and Restrained conditions, it has Total Cover against attacks and other effects outside the remorhaz, and it takes 10 (3d6) Acid damage plus 10 (3d6) Fire damage at the start of each of the remorhaz’s turns. If the remorhaz takes 30 damage or more on a single turn from a creature inside it, the remorhaz must succeed on a DC 15 Constitution saving throw at the end of that turn or regurgitate all swallowed creatures, each of which falls in a space within 5 feet of the remorhaz and has the Prone condition. If the remorhaz dies, any swallowed creature no longer has the Restrained condition and can escape from the corpse by using 15 feet of movement, exiting Prone.

```yaml stats
abilities:
  str: {score: 24, mod: 7, save: 7}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 4, mod: -3, save: -3}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 17
initiative: 5
hp: 195
max_hp: 195
hp_dice: 17d12+85
speed: 40 ft., Burrow 30 ft.
immunities: Cold, Fire
senses: Darkvision 60 ft., Tremorsense 60 ft.; Passive Perception 10
languages: None
cr: 11
xp: 7200
proficiency: 4
attacks:
- name: Bite
  kind: melee
  bonus: 11
  damage:
  - {dice: 2d10+7, type: piercing}
  - {dice: 4d6, type: fire}
  reach: 10
save_actions:
- name: Swallow
  ability: str
  dc: 19
  damage:
  - {dice: 3d6, type: acid}
  - {dice: 3d6, type: fire}
  half_on_save: false
kind: Huge Monstrosity, Unaligned
```
