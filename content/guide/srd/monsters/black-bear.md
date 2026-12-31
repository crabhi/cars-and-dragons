---
title: Black Bear
type: monster
summary: 'Medium Beast, Unaligned. CR 1/2, AC 11, HP 19. Attacks: Rend +4.'
---
### Actions
**Multiattack.** The bear makes two Rend attacks.
**Rend.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Slashing damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 11
initiative: 1
hp: 19
max_hp: 19
hp_dice: 3d8+6
speed: 30 ft., Climb 30 ft., Swim 30 ft.
skills: Perception +5
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: slashing}
  reach: 5
kind: Medium Beast, Unaligned
```
