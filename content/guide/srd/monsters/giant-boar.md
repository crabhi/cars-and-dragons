---
title: Giant Boar
type: monster
summary: 'Large Beast, Unaligned. CR 2, AC 13, HP 42. Attacks: Gore +5.'
---
### Traits
**Bloodied Fury.** The boar has Advantage on melee attack rolls while it is Bloodied.

### Actions
**Gore.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Piercing damage. If the target is a Large or smaller creature and the boar moved 20+ feet straight toward it immediately before the hit, the target takes an extra 7 (2d6) Piercing damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 5}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 5, mod: -3, save: -3}
ac: 13
initiative: 0
hp: 42
max_hp: 42
hp_dice: 5d10+15
speed: 40 ft.
senses: Passive Perception 8
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Gore
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: piercing}
  - {dice: 2d6, type: piercing}
  reach: 5
kind: Large Beast, Unaligned
```
