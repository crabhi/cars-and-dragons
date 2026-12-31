---
title: Minotaur Skeleton
type: monster
summary: 'Large Undead, Lawful Evil. CR 2, AC 12, HP 45. Attacks: Gore +6, Slam +6.'
---
### Actions
**Gore.** Melee Attack Roll: +6, reach 5 ft. Hit: 11 (2d6 + 4) Piercing damage. If the target is a Large or smaller creature and the skeleton moved 20+ feet straight toward it immediately before the hit, the target takes an extra 9 (2d8) Piercing damage and has the Prone condition.
**Slam.** Melee Attack Roll: +6, reach 5 ft. Hit: 15 (2d10 + 4) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 5, mod: -3, save: -3}
ac: 12
initiative: 0
hp: 45
max_hp: 45
hp_dice: 6d10+12
speed: 40 ft.
vulnerabilities: Bludgeoning
immunities: Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 9
languages: Understands Abyssal but can’t speak
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Gore
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+4, type: piercing}
  - {dice: 2d8, type: piercing}
  reach: 5
- name: Slam
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d10+4, type: bludgeoning}
  reach: 5
kind: Large Undead, Lawful Evil
```
