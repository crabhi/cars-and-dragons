---
title: Guard Captain
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 4, AC 18, HP 75. Attacks: Javelin +6, Longsword +6.'
---
### Actions
**Multiattack.** The guard makes two attacks, using Javelin or Longsword in any combination.
**Javelin.** Melee or Ranged Attack Roll: +6, reach 5 ft. or range 30/120 ft. Hit: 14 (3d6 + 4) Piercing damage.
**Longsword.** Melee Attack Roll: +6, reach 5 ft. Hit: 15 (2d10 + 4) Slashing damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 13, mod: 1, save: 1}
ac: 18
initiative: 4
hp: 75
max_hp: 75
hp_dice: 10d8+30
speed: 30 ft.
skills: Athletics +6, Perception +4
gear: Breastplate, Javelins (6), Longsword, Shield
senses: Passive Perception 14
languages: Common
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Javelin
  kind: melee or ranged
  bonus: 6
  damage:
  - {dice: 3d6+4, type: piercing}
  reach: 5
  range: [30, 120]
- name: Longsword
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d10+4, type: slashing}
  reach: 5
kind: Medium or Small Humanoid, Neutral
```
