---
title: Ogre Zombie
type: monster
summary: 'Large Undead, Neutral Evil. CR 2, AC 8, HP 85. Attacks: Slam +6.'
---
### Traits
**Undead Fortitude.** If damage reduces the zombie to 0 Hit Points, it makes a Constitution saving throw (DC 5 plus the damage taken) unless the damage is Radiant or from a Critical Hit. On a successful save, the zombie drops to 1 Hit Point instead.

### Actions
**Slam.** Melee Attack Roll: +6, reach 5 ft. Hit: 13 (2d8 + 4) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 6, mod: -2, save: -2}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 6, mod: -2, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 8
initiative: -2
hp: 85
max_hp: 85
hp_dice: 9d10+36
speed: 30 ft.
immunities: Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 8
languages: Understands Common and Giant but can’t speak
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Slam
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d8+4, type: bludgeoning}
  reach: 5
kind: Large Undead, Neutral Evil
```
