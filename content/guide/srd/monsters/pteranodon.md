---
title: Pteranodon
type: monster
summary: 'Medium Beast (Dinosaur), Unaligned. CR 1/4, AC 13, HP 13. Attacks: Bite +4.'
---
### Traits
**Flyby.** The pteranodon doesn’t provoke an Opportunity Attack when it flies out of an enemy’s reach.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Piercing damage.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 9, mod: -1, save: -1}
  cha: {score: 5, mod: -3, save: -3}
ac: 13
initiative: 2
hp: 13
max_hp: 13
hp_dice: 3d8
speed: 10 ft., Fly 60 ft.
skills: Perception +1
senses: Passive Perception 11
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  reach: 5
kind: Medium Beast (Dinosaur), Unaligned
```
