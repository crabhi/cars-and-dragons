---
title: Warrior Infantry
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1/8, AC 13, HP 9. Attacks: Spear +3.'
---
### Traits
**Pack Tactics.** The warrior has Advantage on an attack roll against a creature if at least one of the warrior’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Spear.** Melee or Ranged Attack Roll: +3, reach 5 ft. or range 20/60 ft. Hit: 4 (1d6 + 1) Piercing damage.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 0
hp: 9
max_hp: 9
hp_dice: 2d8
speed: 30 ft.
gear: Chain Shirt, Spear
senses: Passive Perception 10
languages: Common
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Spear
  kind: melee or ranged
  bonus: 3
  damage:
  - {dice: 1d6+1, type: piercing}
  reach: 5
  range: [20, 60]
kind: Medium or Small Humanoid, Neutral
```
