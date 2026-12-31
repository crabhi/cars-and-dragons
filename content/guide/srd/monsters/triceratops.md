---
title: Triceratops
type: monster
summary: 'Huge Beast (Dinosaur), Unaligned. CR 5, AC 14, HP 114. Attacks: Gore +9.'
---
### Actions
**Multiattack.** The triceratops makes two Gore attacks.
**Gore.** Melee Attack Roll: +9, reach 5 ft. Hit: 19 (2d12 + 6) Piercing damage. If the target is Huge or smaller and the triceratops moved 20+ feet straight toward it immediately before the hit, the target takes an extra 9 (2d8) Piercing damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 22, mod: 6, save: 6}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 14
initiative: -1
hp: 114
max_hp: 114
hp_dice: 12d12+36
speed: 50 ft.
senses: Passive Perception 10
languages: None
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Gore
  kind: melee
  bonus: 9
  damage:
  - {dice: 2d12+6, type: piercing}
  - {dice: 2d8, type: piercing}
  reach: 5
kind: Huge Beast (Dinosaur), Unaligned
```
