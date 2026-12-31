---
title: Giant Crocodile
type: monster
summary: 'Huge Beast, Unaligned. CR 5, AC 14, HP 85. Attacks: Bite +8, Tail +8.'
---
### Traits
**Hold Breath.** The crocodile can hold its breath for 1 hour.

### Actions
**Multiattack.** The crocodile makes one Bite attack and one Tail attack.
**Bite.** Melee Attack Roll: +8, reach 5 ft. Hit: 21 (3d10 + 5) Piercing damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 15). While Grappled, the target has the Restrained condition and can’t be targeted by the crocodile’s Tail.
**Tail.** Melee Attack Roll: +8, reach 10 ft. Hit: 18 (3d8 + 5) Bludgeoning damage. If the target is a Large or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 7, mod: -2, save: -2}
ac: 14
initiative: -1
hp: 85
max_hp: 85
hp_dice: 9d12+27
speed: 30 ft., Swim 50 ft.
skills: Stealth +5
senses: Passive Perception 10
languages: None
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 8
  damage:
  - {dice: 3d10+5, type: piercing}
  reach: 5
- name: Tail
  kind: melee
  bonus: 8
  damage:
  - {dice: 3d8+5, type: bludgeoning}
  reach: 10
kind: Huge Beast, Unaligned
```
