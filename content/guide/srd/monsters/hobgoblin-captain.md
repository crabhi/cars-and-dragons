---
title: Hobgoblin Captain
type: monster
summary: 'Medium Fey (Goblinoid), Lawful Evil. CR 3, AC 17, HP 58. Attacks: Greatsword +4, Longbow +4.'
---
### Traits
**Aura of Authority.** While in a 10-foot Emanation originating from the hobgoblin, the hobgoblin and its allies have Advantage on attack rolls and saving throws, provided the hobgoblin doesn’t have the Incapacitated condition.

### Actions
**Multiattack.** The hobgoblin makes two attacks, using Greatsword or Longbow in any combination.
**Greatsword.** Melee Attack Roll: +4, reach 5 ft. Hit: 9 (2d6 + 2) Slashing damage plus 3 (1d6) Poison damage.
**Longbow.** Ranged Attack Roll: +4, range 150/600 ft. Hit: 6 (1d8 + 2) Piercing damage plus 5 (2d4) Poison damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 13, mod: 1, save: 1}
ac: 17
initiative: 4
hp: 58
max_hp: 58
hp_dice: 9d8+18
speed: 30 ft.
gear: Greatsword, Half Plate Armor, Longbow
senses: Darkvision 60 ft.; Passive Perception 10
languages: Common, Goblin
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Greatsword
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d6+2, type: slashing}
  - {dice: 1d6, type: poison}
  reach: 5
- name: Longbow
  kind: ranged
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  - {dice: 2d4, type: poison}
  range: [150, 600]
kind: Medium Fey (Goblinoid), Lawful Evil
```
