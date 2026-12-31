---
title: Treant
type: monster
summary: 'Huge Plant, Chaotic Good. CR 9, AC 16, HP 138. Attacks: Slam +10, Hail of Bark +10.'
---
### Traits
**Siege Monster.** The treant deals double damage to objects and structures.

### Actions
**Multiattack.** The treant makes two Slam attacks.
**Slam.** Melee Attack Roll: +10, reach 5 ft. Hit: 16 (3d6 + 6) Bludgeoning damage.
**Hail of Bark.** Ranged Attack Roll: +10, range 180 ft. Hit: 28 (4d10 + 6) Piercing damage.
**Animate Trees (1/Day).** The treant magically animates up to two trees it can see within 60 feet of itself. Each tree uses the Treant stat block, except it has Intelligence and Charisma scores of 1, it can’t speak, and it lacks this action. The tree takes its turn immediately after the treant on the same Initiative count, and it obeys the treant. A tree remains animate for 1 day or until it dies, the treant dies, or it is more than 120 feet from the treant. The tree then takes root if possible.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 12, mod: 1, save: 1}
ac: 16
initiative: 3
hp: 138
max_hp: 138
hp_dice: 12d12+60
speed: 30 ft.
vulnerabilities: Fire
resistances: Bludgeoning, Piercing
senses: Passive Perception 13
languages: Common, Druidic, Elvish, Sylvan
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Slam
  kind: melee
  bonus: 10
  damage:
  - {dice: 3d6+6, type: bludgeoning}
  reach: 5
- name: Hail of Bark
  kind: ranged
  bonus: 10
  damage:
  - {dice: 4d10+6, type: piercing}
  range: [180, 180]
kind: Huge Plant, Chaotic Good
```
