---
title: Boar
type: monster
summary: 'Medium Beast, Unaligned. CR 1/4, AC 11, HP 13. Attacks: Gore +3.'
---
### Traits
**Bloodied Fury.** While Bloodied, the boar has Advantage on attack rolls.

### Actions
**Gore.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Piercing damage. If the target is a Medium or smaller creature and the boar moved 20+ feet straight toward it immediately before the hit, the target takes an extra 3 (1d6) Piercing damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 9, mod: -1, save: -1}
  cha: {score: 5, mod: -3, save: -3}
ac: 11
initiative: 0
hp: 13
max_hp: 13
hp_dice: 2d8+4
speed: 40 ft.
senses: Passive Perception 9
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Gore
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+1, type: piercing}
  - {dice: 1d6, type: piercing}
  reach: 5
kind: Medium Beast, Unaligned
```
