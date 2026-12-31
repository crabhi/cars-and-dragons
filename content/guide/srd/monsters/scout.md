---
title: Scout
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1/2, AC 13, HP 16. Attacks: Shortsword +4, Longbow +4.'
---
### Actions
**Multiattack.** The scout makes two attacks, using Shortsword and Longbow in any combination.
**Shortsword.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage.
**Longbow.** Ranged Attack Roll: +4, range 150/600 ft. Hit: 6 (1d8 + 2) Piercing damage.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 11, mod: 0, save: 0}
ac: 13
initiative: 2
hp: 16
max_hp: 16
hp_dice: 3d8+3
speed: 30 ft.
skills: Nature +4, Perception +5, Stealth +6, Survival +5
gear: Leather Armor, Longbow, Shortsword
senses: Passive Perception 15
languages: Common plus one other language
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Shortsword
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  reach: 5
- name: Longbow
  kind: ranged
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  range: [150, 600]
kind: Medium or Small Humanoid, Neutral
```
