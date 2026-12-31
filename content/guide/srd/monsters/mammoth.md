---
title: Mammoth
type: monster
summary: 'Huge Beast, Unaligned. CR 6, AC 13, HP 126. Attacks: Gore +10.'
---
### Actions
**Multiattack.** The mammoth makes two Gore attacks.
**Gore.** Melee Attack Roll: +10, reach 10 ft. Hit: 18 (2d10 + 7) Piercing damage. If the target is a Huge or smaller creature and the mammoth moved 20+ feet straight toward it immediately before the hit, the target has the Prone condition.

### Bonus Actions
**Trample.** Dexterity Saving Throw: DC 18, one creature within 5 feet that has the Prone condition. Failure: 29 (4d10 + 7) Bludgeoning damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 24, mod: 7, save: 10}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 21, mod: 5, save: 8}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 13
initiative: 2
hp: 126
max_hp: 126
hp_dice: 11d12+55
speed: 50 ft.
senses: Passive Perception 10
languages: None
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Gore
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d10+7, type: piercing}
  reach: 10
save_actions:
- name: Trample
  ability: dex
  dc: 18
  damage:
  - {dice: 4d10+7, type: bludgeoning}
  half_on_save: true
kind: Huge Beast, Unaligned
```
