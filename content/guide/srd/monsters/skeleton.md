---
title: Skeleton
type: monster
summary: 'Medium Undead, Lawful Evil. CR 1/4, AC 14, HP 13. Attacks: Shortsword +5, Shortbow +5.'
---
### Actions
**Shortsword.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Piercing damage.
**Shortbow.** Ranged Attack Roll: +5, range 80/320 ft. Hit: 6 (1d6 + 3) Piercing damage.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 5, mod: -3, save: -3}
ac: 14
initiative: 3
hp: 13
max_hp: 13
hp_dice: 2d8+4
speed: 30 ft.
vulnerabilities: Bludgeoning
immunities: Poison; Exhaustion, Poisoned
gear: Shortbow, Shortsword
senses: Darkvision 60 ft.; Passive Perception 9
languages: Understands Common plus one other language but can’t speak
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Shortsword
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: piercing}
  reach: 5
- name: Shortbow
  kind: ranged
  bonus: 5
  damage:
  - {dice: 1d6+3, type: piercing}
  range: [80, 320]
kind: Medium Undead, Lawful Evil
```
