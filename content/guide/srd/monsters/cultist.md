---
title: Cultist
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1/8, AC 12, HP 9. Attacks: Ritual Sickle +3.'
---
### Actions
**Ritual Sickle.** Melee Attack Roll: +3, reach 5 ft. Hit: 3 (1d4 + 1) Slashing damage plus 1 Necrotic damage.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 10, mod: 0, save: 0}
ac: 12
initiative: 1
hp: 9
max_hp: 9
hp_dice: 2d8
speed: 30 ft.
skills: Deception +2, Religion +2
gear: Leather Armor, Sickle
senses: Passive Perception 10
languages: Common
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Ritual Sickle
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d4+1, type: slashing}
  - {dice: '1', type: necrotic}
  reach: 5
kind: Medium or Small Humanoid, Neutral
```
