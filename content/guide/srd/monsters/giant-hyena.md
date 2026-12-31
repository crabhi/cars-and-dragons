---
title: Giant Hyena
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 12, HP 45. Attacks: Bite +5.'
---
### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Piercing damage.

### Bonus Actions
**Rampage (1/Day).** Immediately after dealing damage to a creature that was already Bloodied, the hyena can move up to half its Speed, and it makes one Bite attack.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 45
max_hp: 45
hp_dice: 6d10+12
speed: 50 ft.
skills: Perception +3
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
