---
title: Will-o'-Wisp
type: monster
summary: 'Tiny Undead, Chaotic Evil. CR 2, AC 19, HP 27. Attacks: Shock +4.'
---
### Traits
**Ephemeral.** The wisp can’t wear or carry anything.
**Illumination.** The wisp sheds Bright Light in a 20-foot radius and Dim Light for an additional 20 feet.
**Incorporeal Movement.** The wisp can move through other creatures and objects as if they were Difficult Terrain. It takes 5 (1d10) Force damage if it ends its turn inside an object.

### Actions
**Shock.** Melee Attack Roll: +4, reach 5 ft. Hit: 11 (2d8 + 2) Lightning damage.

### Bonus Actions
**Consume Life.** Constitution Saving Throw: DC 10, one living creature the wisp can see within 5 feet that has 0 Hit Points. Failure: The target dies, and the wisp regains 10 (3d6) Hit Points.
**Vanish.** The wisp and its light have the Invisible condition until the wisp’s Concentration ends on this effect, which ends early immediately after the wisp makes an attack roll or uses Consume Life.

```yaml stats
abilities:
  str: {score: 1, mod: -5, save: -5}
  dex: {score: 28, mod: 9, save: 9}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 13, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 11, mod: 0, save: 0}
ac: 19
initiative: 9
hp: 27
max_hp: 27
hp_dice: 11d4
speed: 5 ft., Fly 50 ft. (hover)
resistances: Acid, Bludgeoning, Cold, Fire, Necrotic, Piercing, Slashing
immunities: Lightning, Poison; Exhaustion, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 120 ft.; Passive Perception 12
languages: Common plus one other language
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Shock
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d8+2, type: lightning}
  reach: 5
save_actions:
- name: Consume Life
  ability: con
  dc: 10
  damage: []
  half_on_save: false
kind: Tiny Undead, Chaotic Evil
```
