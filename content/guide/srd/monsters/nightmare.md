---
title: Nightmare
type: monster
summary: 'Large Fiend, Neutral Evil. CR 3, AC 13, HP 68. Attacks: Hooves +6.'
---
### Traits
**Confer Fire Resistance.** The nightmare can grant Resistance to Fire damage to a rider while it is on the nightmare.
**Illumination.** The nightmare sheds Bright Light in a 10foot radius and Dim Light for an additional 10 feet.

### Actions
**Hooves.** Melee Attack Roll: +6, reach 5 ft. Hit: 13 (2d8 + 4) Bludgeoning damage plus 10 (3d6) Fire damage.
**Ethereal Stride.** The nightmare and up to three willing creatures within 5 feet of it teleport to the Ethereal Plane from the Material Plane or vice versa.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 15, mod: 2, save: 2}
ac: 13
initiative: 2
hp: 68
max_hp: 68
hp_dice: 8d10+24
speed: 60 ft., Fly 90 ft. (hover)
immunities: Fire
senses: Passive Perception 11
languages: Understands Abyssal, Common, and Infernal but can’t speak
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Hooves
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d8+4, type: bludgeoning}
  - {dice: 3d6, type: fire}
  reach: 5
kind: Large Fiend, Neutral Evil
```
