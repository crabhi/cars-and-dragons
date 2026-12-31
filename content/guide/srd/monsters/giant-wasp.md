---
title: Giant Wasp
type: monster
summary: 'Medium Beast, Unaligned. CR 1/2, AC 13, HP 22. Attacks: Sting +4.'
---
### Traits
**Flyby.** The wasp doesn’t provoke an Opportunity Attack when it flies out of an enemy’s reach.

### Actions
**Sting.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage plus 5 (2d4) Poison damage.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 13
initiative: 2
hp: 22
max_hp: 22
hp_dice: 5d8
speed: 10 ft., Fly 50 ft.
senses: Passive Perception 10
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Sting
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 2d4, type: poison}
  reach: 5
kind: Medium Beast, Unaligned
```
