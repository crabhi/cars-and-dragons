---
title: Minotaur of Baphomet
type: monster
summary: 'Large Monstrosity, Chaotic Evil. CR 3, AC 14, HP 85. Attacks: Abyssal Glaive +6, Gore (Recharge 5–6) +6.'
---
### Actions
**Abyssal Glaive.** Melee Attack Roll: +6, reach 10 ft. Hit: 10 (1d12 + 4) Slashing damage plus 10 (3d6) Necrotic damage.
**Gore (Recharge 5–6).** Melee Attack Roll: +6, reach 5 ft. Hit: 18 (4d6 + 4) Piercing damage. If the target is a Large or smaller creature and the minotaur moved 10+ feet straight toward it immediately before the hit, the target takes an extra 10 (3d6) Piercing damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 9, mod: -1, save: -1}
ac: 14
initiative: 0
hp: 85
max_hp: 85
hp_dice: 10d10+30
speed: 40 ft.
skills: Perception +7, Survival +7
senses: Darkvision 60 ft.; Passive Perception 17
languages: Abyssal
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Abyssal Glaive
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d12+4, type: slashing}
  - {dice: 3d6, type: necrotic}
  reach: 10
- name: Gore (Recharge 5–6)
  kind: melee
  bonus: 6
  damage:
  - {dice: 4d6+4, type: piercing}
  - {dice: 3d6, type: piercing}
  reach: 5
kind: Large Monstrosity, Chaotic Evil
```
