---
title: Axe Beak
type: monster
summary: 'Large Monstrosity, Unaligned. CR 1/4, AC 11, HP 19. Attacks: Beak +4.'
---
### Actions
**Beak.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Slashing damage.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 11
initiative: 1
hp: 19
max_hp: 19
hp_dice: 3d10+3
speed: 50 ft.
senses: Passive Perception 10
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Beak
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: slashing}
  reach: 5
kind: Large Monstrosity, Unaligned
```
