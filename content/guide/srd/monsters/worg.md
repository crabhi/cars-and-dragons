---
title: Worg
type: monster
summary: 'Large Fey, Neutral Evil. CR 1/2, AC 13, HP 26. Attacks: Bite +5.'
---
### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage, and the next attack roll made against the target before the start of the worg’s next turn has Advantage.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 1
hp: 26
max_hp: 26
hp_dice: 4d10+4
speed: 50 ft.
skills: Perception +4
senses: Darkvision 60 ft.; Passive Perception 14
languages: Goblin, Worg
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  reach: 5
kind: Large Fey, Neutral Evil
```
