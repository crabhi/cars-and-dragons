---
title: Bandit
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1/8, AC 12, HP 11. Attacks: Scimitar +3, Light Crossbow +3.'
---
### Actions
**Scimitar.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Slashing damage.
**Light Crossbow.** Ranged Attack Roll: +3, range 80/320 ft. Hit: 5 (1d8 + 1) Piercing damage.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 12
initiative: 1
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 30 ft.
gear: Leather Armor, Light Crossbow, Scimitar
senses: Passive Perception 10
languages: Common, Thieves’ Cant
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Scimitar
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+1, type: slashing}
  reach: 5
- name: Light Crossbow
  kind: ranged
  bonus: 3
  damage:
  - {dice: 1d8+1, type: piercing}
  range: [80, 320]
kind: Medium or Small Humanoid, Neutral
```
