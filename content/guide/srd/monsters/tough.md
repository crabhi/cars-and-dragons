---
title: Tough
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1/2, AC 12, HP 32. Attacks: Mace +4, Heavy Crossbow +3.'
---
### Traits
**Pack Tactics.** The tough has Advantage on an attack roll against a creature if at least one of the tough’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Mace.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Bludgeoning damage.
**Heavy Crossbow.** Ranged Attack Roll: +3, range 100/400 ft. Hit: 6 (1d10 + 1) Piercing damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 11, mod: 0, save: 0}
ac: 12
initiative: 1
hp: 32
max_hp: 32
hp_dice: 5d8+10
speed: 30 ft.
gear: Heavy Crossbow, Leather Armor, Mace
senses: Passive Perception 10
languages: Common
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Mace
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: bludgeoning}
  reach: 5
- name: Heavy Crossbow
  kind: ranged
  bonus: 3
  damage:
  - {dice: 1d10+1, type: piercing}
  range: [100, 400]
kind: Medium or Small Humanoid, Neutral
```
