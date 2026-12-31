---
title: Tough Boss
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 4, AC 16, HP 82. Attacks: Warhammer +5, Heavy Crossbow +4.'
---
### Traits
**Pack Tactics.** The tough has Advantage on an attack roll against a creature if at least one of the tough’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Multiattack.** The tough makes two attacks, using Warhammer or Heavy Crossbow in any combination.
**Warhammer.** Melee Attack Roll: +5, reach 5 ft. Hit: 12 (2d8 + 3) Bludgeoning damage. If the target is a Large or smaller creature, the tough pushes the target up to 10 feet straight away from itself.
**Heavy Crossbow.** Ranged Attack Roll: +4, range 100/400 ft. Hit: 13 (2d10 + 2) Piercing damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 5}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 5}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 11, mod: 0, save: 2}
ac: 16
initiative: 2
hp: 82
max_hp: 82
hp_dice: 11d8+33
speed: 30 ft.
gear: Chain Mail, Heavy Crossbow, Warhammer
senses: Passive Perception 10
languages: Common plus one other language
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Warhammer
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d8+3, type: bludgeoning}
  reach: 5
- name: Heavy Crossbow
  kind: ranged
  bonus: 4
  damage:
  - {dice: 2d10+2, type: piercing}
  range: [100, 400]
kind: Medium or Small Humanoid, Neutral
```
