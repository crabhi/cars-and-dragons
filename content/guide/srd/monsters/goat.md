---
title: Goat
type: monster
summary: 'Medium Beast, Unaligned. CR 0, AC 10, HP 4. Attacks: Ram +2.'
---
### Actions
**Ram.** Melee Attack Roll: +2, reach 5 ft. Hit: 1 Blud-
geoning damage, or 2 (1d4) Bludgeoning damage if the goat moved 20+ feet straight toward the target immediately before the hit.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 2}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 10
initiative: 0
hp: 4
max_hp: 4
hp_dice: 1d8
speed: 40 ft., Climb 30 ft.
skills: Perception +2
senses: Darkvision 60 ft.; Passive Perception 12
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Ram
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d4, type: bludgeoning, when: if the goat moved 20+ feet straight toward the target immediately before the hit}
  reach: 5
kind: Medium Beast, Unaligned
```
