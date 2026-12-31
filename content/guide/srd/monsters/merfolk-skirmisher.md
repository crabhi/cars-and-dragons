---
title: Merfolk Skirmisher
type: monster
summary: 'Medium Elemental, Neutral. CR 1/8, AC 11, HP 11. Attacks: Ocean Spear +2.'
---
### Traits
**Amphibious.** The merfolk can breathe air and water.

### Actions
**Ocean Spear.** Melee or Ranged Attack Roll: +2, reach 5 ft. or range 20/60 ft. Hit: 3 (1d6) Piercing damage plus 2 (1d4) Cold damage. If the target is a creature, its Speed decreases by 10 feet until the end of its next turn. Hit or Miss: The spear magically returns to the merfolk’s hand immediately after a ranged attack.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 12, mod: 1, save: 1}
ac: 11
initiative: 1
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 10 ft., Swim 40 ft.
senses: Passive Perception 12
languages: Common, Primordial (Aquan)
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Ocean Spear
  kind: melee or ranged
  bonus: 2
  damage:
  - {dice: 1d6, type: piercing}
  - {dice: 1d4, type: cold}
  reach: 5
  range: [20, 60]
kind: Medium Elemental, Neutral
```
