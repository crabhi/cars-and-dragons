---
title: Kobold Warrior
type: monster
summary: 'Small Dragon, Neutral. CR 1/8, AC 14, HP 7. Attacks: Dagger +4.'
---
### Traits
**Pack Tactics.** The kobold has Advantage on an attack roll against a creature if at least one of the kobold’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.
**Sunlight Sensitivity.** While in sunlight, the kobold has Disadvantage on ability checks and attack rolls.

### Actions
**Dagger.** Melee or Ranged Attack Roll: +4, reach 5 ft. or range 20/60 ft. Hit: 4 (1d4 + 2) Piercing damage.

```yaml stats
abilities:
  str: {score: 7, mod: -2, save: -2}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 9, mod: -1, save: -1}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 8, mod: -1, save: -1}
ac: 14
initiative: 2
hp: 7
max_hp: 7
hp_dice: 3d6-3
speed: 30 ft.
gear: Daggers (3)
senses: Darkvision 60 ft.; Passive Perception 8
languages: Common, Draconic
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Dagger
  kind: melee or ranged
  bonus: 4
  damage:
  - {dice: 1d4+2, type: piercing}
  reach: 5
  range: [20, 60]
kind: Small Dragon, Neutral
```
