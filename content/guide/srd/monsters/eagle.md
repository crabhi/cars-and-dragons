---
title: Eagle
type: monster
summary: 'Small Beast, Unaligned. CR 0, AC 12, HP 4. Attacks: Talons +4.'
---
### Actions
**Talons.** Melee Attack Roll: +4, reach 5 feet. Hit: 4 (1d4 + 2) Slashing damage.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 4
max_hp: 4
hp_dice: 1d6+1
speed: 10 ft., Fly 60 ft.
skills: Perception +6
senses: Passive Perception 16
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Talons
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: slashing}
  reach: 5
kind: Small Beast, Unaligned
```
