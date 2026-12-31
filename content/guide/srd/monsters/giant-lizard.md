---
title: Giant Lizard
type: monster
summary: 'Large Beast, Unaligned. CR 1/4, AC 12, HP 19. Attacks: Bite +4.'
---
### Traits
**Spider Climb.** The lizard can climb difficult surfaces, including along ceilings, without needing to make an ability check.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Piercing damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 12
initiative: 1
hp: 19
max_hp: 19
hp_dice: 3d10+3
speed: 40 ft., Climb 40 ft.
senses: Darkvision 60 ft.; Passive Perception 10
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
kind: Large Beast, Unaligned
```
