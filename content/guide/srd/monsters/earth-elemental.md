---
title: Earth Elemental
type: monster
summary: 'Large Elemental, Neutral. CR 5, AC 17, HP 147. Attacks: Slam +8, Rock Launch +8.'
---
### Traits
**Earth Glide.** The elemental can burrow through nonmagical, unworked earth and stone. While doing so, the elemental doesn’t disturb the material it moves through.
**Siege Monster.** The elemental deals double damage to objects and structures.

### Actions
**Multiattack.** The elemental makes two attacks, using Slam or Rock Launch in any combination.
**Slam.** Melee Attack Roll: +8, reach 10 ft. Hit: 14 (2d8 + 5) Bludgeoning damage.
**Rock Launch.** Ranged Attack Roll: +8, range 60 ft. Hit: 8 (1d6 + 5) Bludgeoning damage. If the target is a Large or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 20, mod: 5, save: 5}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 20, mod: 5, save: 5}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 17
initiative: -1
hp: 147
max_hp: 147
hp_dice: 14d10+70
speed: 30 ft., Burrow 30 ft.
vulnerabilities: Thunder
immunities: Poison; Exhaustion, Paralyzed, Petrified, Poisoned, Unconscious
senses: Darkvision 60 ft., Tremorsense 60 ft.; Passive Perception 10
languages: Primordial (Terran)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Slam
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d8+5, type: bludgeoning}
  reach: 10
- name: Rock Launch
  kind: ranged
  bonus: 8
  damage:
  - {dice: 1d6+5, type: bludgeoning}
  range: [60, 60]
kind: Large Elemental, Neutral
```
