---
title: Invisible Stalker
type: monster
summary: 'Large Elemental, Neutral. CR 6, AC 14, HP 97. Attacks: Wind Swipe +7.'
---
### Traits
**Air Form.** The stalker can enter an enemy’s space and stop there. It can move through a space as narrow as 1 inch without expending extra movement to do so.
**Invisibility.** The stalker has the Invisible condition.

### Actions
**Multiattack.** The stalker makes three Wind Swipe attacks. It can replace one attack with a use of Vortex.
**Wind Swipe.** Melee Attack Roll: +7, reach 5 ft. Hit: 11 (2d6 + 4) Force damage.
**Vortex.** Constitution Saving Throw: DC 14, one Large or smaller creature in the stalker’s space. Failure: 7 (1d8 + 3) Thunder damage, and the target has the Grappled condition (escape DC 13). Until the grapple ends, the target can’t cast spells with a Verbal component and takes 7 (2d6) Thunder damage at the start of each of the stalker’s turns.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 19, mod: 4, save: 4}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 15, mod: 2, save: 2}
  cha: {score: 11, mod: 0, save: 0}
ac: 14
initiative: 7
hp: 97
max_hp: 97
hp_dice: 13d10+26
speed: 50 ft., Fly 50 ft. (hover)
skills: Perception +8, Stealth +10
resistances: Bludgeoning, Piercing, Slashing
immunities: Poison; Exhaustion, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 60 ft.; Passive Perception 18
languages: Common, Primordial (Auran)
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Wind Swipe
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: force}
  reach: 5
save_actions:
- name: Vortex
  ability: con
  dc: 14
  damage:
  - {dice: 1d8+3, type: thunder}
  - {dice: 2d6, type: thunder}
  half_on_save: false
kind: Large Elemental, Neutral
```
