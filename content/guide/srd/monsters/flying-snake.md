---
title: Flying Snake
type: monster
summary: 'Tiny Monstrosity, Unaligned. CR 1/8, AC 14, HP 5. Attacks: Bite +4.'
---
### Traits
**Flyby.** The snake doesn’t provoke an Opportunity Attack when it flies out of an enemy’s reach.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 1 Piercing damage plus 5 (2d4) Poison damage.

```yaml stats
abilities:
  str: {score: 4, mod: -3, save: -3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 14
initiative: 2
hp: 5
max_hp: 5
hp_dice: 2d4
speed: 30 ft., Fly 60 ft., Swim 30 ft.
senses: Blindsight 10 ft.; Passive Perception 11
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: '1', type: piercing}
  - {dice: 2d4, type: poison}
  reach: 5
kind: Tiny Monstrosity, Unaligned
```
