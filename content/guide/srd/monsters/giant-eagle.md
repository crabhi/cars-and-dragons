---
title: Giant Eagle
type: monster
summary: 'Large Celestial, Neutral Good. CR 1, AC 13, HP 26. Attacks: Rend +5.'
---
### Actions
**Multiattack.** The eagle makes two Rend attacks.
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Slashing damage plus 3 (1d6) Radiant damage.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 10, mod: 0, save: 0}
ac: 13
initiative: 3
hp: 26
max_hp: 26
hp_dice: 4d10+4
speed: 10 ft., Fly 80 ft.
skills: Perception +6
resistances: Necrotic, Radiant
senses: Passive Perception 16
languages: Celestial; understands Common and Primordial (Auran) but can’t speak them
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: slashing}
  - {dice: 1d6, type: radiant}
  reach: 5
kind: Large Celestial, Neutral Good
```
