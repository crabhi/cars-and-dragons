---
title: Efreeti
type: monster
summary: 'Large Elemental (Genie), Neutral. CR 11, AC 17, HP 212. Attacks: Heated Blade +10, Hurl Flame +8.'
---
### Traits
**Elemental Restoration.** If the efreeti dies outside the Elemental Plane of Fire, its body dissolves into ash, and it gains a new body in 1d4 days, reviving with all its Hit Points somewhere on the Plane of Fire.
**Magic Resistance.** The efreeti has Advantage on saving throws against spells and other magical effects.
**Wishes.** The efreeti has a 30 percent chance of knowing the Wish spell. If the efreeti knows it, the efreeti can cast it only on behalf of a non-genie creature who communicates a wish in a way the efreeti can understand. If the efreeti casts the spell for the creature, the efreeti suffers none of the spell’s stress. Once the efreeti has cast it three times, the efreeti can’t do so again for 365 days.

### Actions
**Multiattack.** The efreeti makes three attacks, using Heated Blade or Hurl Flame in any combination.
**Heated Blade.** Melee Attack Roll: +10, reach 5 ft. Hit: 13 (2d6 + 6) Slashing damage plus 13 (2d12) Fire damage.
**Hurl Flame.** Ranged Attack Roll: +8, range 120 ft. Hit: 24 (7d6) Fire damage.
**Spellcasting.** The efreeti casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 16):
**At Will:** Detect Magic, Elementalism
**1/Day Each:** Gaseous Form, Invisibility, Major Image, Plane Shift, Tongues, Wall of Fire (level 7 version)

```yaml stats
abilities:
  str: {score: 22, mod: 6, save: 6}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 24, mod: 7, save: 7}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 6}
  cha: {score: 19, mod: 4, save: 8}
ac: 17
initiative: 1
hp: 212
max_hp: 212
hp_dice: 17d10+119
speed: 40 ft., Fly 60 ft. (hover)
immunities: Fire
senses: Darkvision 120 ft.; Passive Perception 12
languages: Primordial (Ignan)
cr: 11
xp: 7200
proficiency: 4
attacks:
- name: Heated Blade
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d6+6, type: slashing}
  - {dice: 2d12, type: fire}
  reach: 5
- name: Hurl Flame
  kind: ranged
  bonus: 8
  damage:
  - {dice: 7d6, type: fire}
  range: [120, 120]
kind: Large Elemental (Genie), Neutral
```
