---
title: Elephant
type: monster
summary: 'Huge Beast, Unaligned. CR 4, AC 12, HP 76. Attacks: Gore +8.'
---
### Actions
**Multiattack.** The elephant makes two Gore attacks.
**Gore.** Melee Attack Roll: +8, reach 5 ft. Hit: 15 (2d8 + 6) Piercing damage. If the target is a Huge or smaller creature and the elephant moved 20+ feet straight toward it immediately before the hit, the target has the Prone condition.

### Bonus Actions
**Trample.** Dexterity Saving Throw: DC 16, one creature within 5 feet that has the Prone condition. Failure: 17 (2d10 + 6) Bludgeoning damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 22, mod: 6, save: 6}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 12
initiative: -1
hp: 76
max_hp: 76
hp_dice: 8d12+24
speed: 40 ft.
senses: Passive Perception 10
languages: None
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Gore
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d8+6, type: piercing}
  reach: 5
save_actions:
- name: Trample
  ability: dex
  dc: 16
  damage:
  - {dice: 2d10+6, type: bludgeoning}
  half_on_save: true
kind: Huge Beast, Unaligned
```
