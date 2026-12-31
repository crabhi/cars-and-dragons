---
title: Warhorse Skeleton
type: monster
summary: 'Large Undead, Lawful Evil. CR 1/2, AC 13, HP 22. Attacks: Hooves +6.'
---
### Actions
**Hooves.** Melee Attack Roll: +6, reach 5 ft. Hit: 7 (1d6 + 4) Bludgeoning damage. If the target is a Large or smaller creature and the skeleton moved 20+ feet straight toward it immediately before the hit, the target has the Prone condition.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 5, mod: -3, save: -3}
ac: 13
initiative: 1
hp: 22
max_hp: 22
hp_dice: 3d10+6
speed: 60 ft.
vulnerabilities: Bludgeoning
immunities: Poison; Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 9
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Hooves
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d6+4, type: bludgeoning}
  reach: 5
kind: Large Undead, Lawful Evil
```
