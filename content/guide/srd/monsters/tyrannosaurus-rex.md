---
title: Tyrannosaurus Rex
type: monster
summary: 'Huge Beast (Dinosaur), Unaligned. CR 8, AC 13, HP 136. Attacks: Bite +10, Tail +10.'
---
### Actions
**Multiattack.** The tyrannosaurus makes one Bite attack and one Tail attack.
**Bite.** Melee Attack Roll: +10, reach 10 ft. Hit: 33 (4d12 + 7) Piercing damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 17). While Grappled, the target has the Restrained condition and can’t be targeted by the tyrannosaurus’s Tail.
**Tail.** Melee Attack Roll: +10, reach 15 ft. Hit: 25 (4d8 + 7) Bludgeoning damage. If the target is a Huge or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 25, mod: 7, save: 10}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 19, mod: 4, save: 4}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 4}
  cha: {score: 9, mod: -1, save: -1}
ac: 13
initiative: 3
hp: 136
max_hp: 136
hp_dice: 13d12+52
speed: 50 ft.
skills: Perception +4
senses: Passive Perception 14
languages: None
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 10
  damage:
  - {dice: 4d12+7, type: piercing}
  reach: 10
- name: Tail
  kind: melee
  bonus: 10
  damage:
  - {dice: 4d8+7, type: bludgeoning}
  reach: 15
kind: Huge Beast (Dinosaur), Unaligned
```
