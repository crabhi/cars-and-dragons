---
title: Dryad
type: monster
summary: 'Medium Fey, Neutral. CR 1, AC 16, HP 22. Attacks: Vine Lash +6, Thorn Burst +6.'
---
### Traits
**Magic Resistance.** The dryad has Advantage on saving throws against spells and other magical effects.
**Speak with Beasts and Plants.** The dryad can communicate with Beasts and Plants as if they shared a language.

### Actions
**Multiattack.** The dryad makes one Vine Lash or Thorn Burst attack, and it can use Spellcasting to cast Charm Monster.
**Vine Lash.** Melee Attack Roll: +6, reach 10 ft. Hit: 8 (1d8 + 4) Slashing damage.
**Thorn Burst.** Ranged Attack Roll: +6, range 60 ft. Hit: 7 (1d6 + 4) Piercing damage.
**Spellcasting.** The dryad casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 14):
**At Will:** Animal Friendship, Charm Monster (lasts 24 hours; ends early if the dryad casts the spell again), Druidcraft
**1/Day Each:** Entangle, Pass without Trace

### Bonus Actions
**Tree Stride.** If within 5 feet of a Large or bigger tree, the dryad teleports to an unoccupied space within 5 feet of a second Large or bigger tree that is within 60 feet of the previous tree.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 15, mod: 2, save: 2}
  cha: {score: 18, mod: 4, save: 4}
ac: 16
initiative: 1
hp: 22
max_hp: 22
hp_dice: 5d8
speed: 30 ft.
skills: Perception +4, Stealth +5
senses: Darkvision 60 ft.; Passive Perception 14
languages: Elvish, Sylvan
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Vine Lash
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d8+4, type: slashing}
  reach: 10
- name: Thorn Burst
  kind: ranged
  bonus: 6
  damage:
  - {dice: 1d6+4, type: piercing}
  range: [60, 60]
kind: Medium Fey, Neutral
```
