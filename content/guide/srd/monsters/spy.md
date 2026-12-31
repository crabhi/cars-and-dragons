---
title: Spy
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1, AC 12, HP 27. Attacks: Shortsword +4, Hand Crossbow +4.'
---
### Actions
**Shortsword.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage plus 7 (2d6) Poison damage.
**Hand Crossbow.** Ranged Attack Roll: +4, range 30/120 ft. Hit: 5 (1d6 + 2) Piercing damage plus 7 (2d6) Poison damage.

### Bonus Actions
**Cunning Action.** The spy takes the Dash, Disengage, or Hide action.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 16, mod: 3, save: 3}
ac: 12
initiative: 4
hp: 27
max_hp: 27
hp_dice: 6d8
speed: 30 ft., Climb 30 ft.
skills: Deception +5, Insight +4, Investigation +5, Perception +6, Sleight of Hand +4, Stealth +6
gear: Hand Crossbow, Shortsword, Thieves’ Tools
senses: Passive Perception 16
languages: Common plus one other language
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Shortsword
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 2d6, type: poison}
  reach: 5
- name: Hand Crossbow
  kind: ranged
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 2d6, type: poison}
  range: [30, 120]
kind: Medium or Small Humanoid, Neutral
```
