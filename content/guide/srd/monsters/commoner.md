---
title: Commoner
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 0, AC 10, HP 4. Attacks: Club +2.'
---
### Traits
**Training.** The commoner has proficiency in one skill of the GM’s choice and has Advantage whenever it makes an ability check using that skill.

### Actions
**Club.** Melee Attack Roll: +2, reach 5 ft. Hit: 2 (1d4) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 10
initiative: 0
hp: 4
max_hp: 4
hp_dice: 1d8
speed: 30 ft.
gear: Club
senses: Passive Perception 10
languages: Common
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Club
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d4, type: bludgeoning}
  reach: 5
kind: Medium or Small Humanoid, Neutral
```
