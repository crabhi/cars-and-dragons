---
title: Hobgoblin Warrior
type: monster
summary: 'Medium Fey (Goblinoid), Lawful Evil. CR 1/2, AC 18, HP 11. Attacks: Longsword +3, Longbow +3.'
---
### Traits
**Pack Tactics.** The hobgoblin has Advantage on an attack roll against a creature if at least one of the hobgoblin’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Longsword.** Melee Attack Roll: +3, reach 5 ft. Hit: 12 (2d10 + 1) Slashing damage.
**Longbow.** Ranged Attack Roll: +3, range 150/600 ft. Hit: 5 (1d8 + 1) Piercing damage plus 7 (3d4) Poison damage.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 9, mod: -1, save: -1}
ac: 18
initiative: 3
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 30 ft.
gear: Half Plate Armor, Longbow, Longsword, Shield
senses: Darkvision 60 ft.; Passive Perception 10
languages: Common, Goblin
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Longsword
  kind: melee
  bonus: 3
  damage:
  - {dice: 2d10+1, type: slashing}
  reach: 5
- name: Longbow
  kind: ranged
  bonus: 3
  damage:
  - {dice: 1d8+1, type: piercing}
  - {dice: 3d4, type: poison}
  range: [150, 600]
kind: Medium Fey (Goblinoid), Lawful Evil
```
