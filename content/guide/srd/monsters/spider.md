---
title: Spider
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 12, HP 1. Attacks: Bite +4.'
---
### Traits
**Spider Climb.** The spider can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Web Walker.** The spider ignores movement restrictions caused by webs, and the spider knows the location of any other creature in contact with the same web.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 1 Piercing damage plus 2 (1d4) Poison damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 8, mod: -1, save: -1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 2, mod: -4, save: -4}
ac: 12
initiative: 2
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 20 ft., Climb 20 ft.
skills: Stealth +4
senses: Darkvision 30 ft.; Passive Perception 10
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: '1', type: piercing}
  - {dice: 1d4, type: poison}
  reach: 5
kind: Tiny Beast, Unaligned
```
