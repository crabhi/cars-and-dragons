---
title: Lizard
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 10, HP 2. Attacks: Bite +2.'
---
### Traits
**Spider Climb.** The lizard can climb difficult surfaces, including along ceilings, without needing to make an ability check.

### Actions
**Bite.** Melee Attack Roll: +2, reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 3, mod: -4, save: -4}
ac: 10
initiative: 0
hp: 2
max_hp: 2
hp_dice: 1d4
speed: 20 ft., Climb 20 ft.
senses: Darkvision 30 ft.; Passive Perception 9
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 2
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
