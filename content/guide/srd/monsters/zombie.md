---
title: Zombie
type: monster
summary: 'Medium Undead, Neutral Evil. CR 1/4, AC 8, HP 15. Attacks: Slam +3.'
---
### Traits
**Undead Fortitude.** If damage reduces the zombie to 0 Hit Points, it makes a Constitution saving throw (DC 5 plus the damage taken) unless the damage is Radiant or from a Critical Hit. On a successful save, the zombie drops to 1 Hit Point instead.

### Actions
**Slam.** Melee Attack Roll: +3, reach 5 ft. Hit: 5 (1d8 + 1) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 6, mod: -2, save: -2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 6, mod: -2, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 8
initiative: -2
hp: 15
max_hp: 15
hp_dice: 2d8+6
speed: 20 ft.
immunities: Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 8
languages: Understands Common plus one other language but can’t speak
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Slam
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d8+1, type: bludgeoning}
  reach: 5
kind: Medium Undead, Neutral Evil
```
