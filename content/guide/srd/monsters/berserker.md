---
title: Berserker
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 2, AC 13, HP 67. Attacks: Greataxe +5.'
---
### Traits
**Bloodied Frenzy.** While Bloodied, the berserker has Advantage on attack rolls and saving throws.

### Actions
**Greataxe.** Melee Attack Roll: +5, reach 5 ft. Hit: 9 (1d12 + 3) Slashing damage.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 9, mod: -1, save: -1}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 9, mod: -1, save: -1}
ac: 13
initiative: 1
hp: 67
max_hp: 67
hp_dice: 9d8+27
speed: 30 ft.
gear: Greataxe, Hide Armor
senses: Passive Perception 10
languages: Common
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Greataxe
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d12+3, type: slashing}
  reach: 5
kind: Medium or Small Humanoid, Neutral
```
