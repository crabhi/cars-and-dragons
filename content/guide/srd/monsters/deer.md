---
title: Deer
type: monster
summary: 'Medium Beast, Unaligned. CR 0, AC 13, HP 4. Attacks: Ram +2.'
---
### Traits
**Agile.** The deer doesn’t provoke an Opportunity Attack when it moves out of an enemy’s reach.

### Actions
**Ram.** Melee Attack Roll: +2, reach 5 ft. Hit: 2 (1d4) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 5, mod: -3, save: -3}
ac: 13
initiative: 3
hp: 4
max_hp: 4
hp_dice: 1d8
speed: 50 ft.
skills: Perception +4
senses: Darkvision 60 ft.; Passive Perception 14
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Ram
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d4, type: bludgeoning}
  reach: 5
kind: Medium Beast, Unaligned
```
