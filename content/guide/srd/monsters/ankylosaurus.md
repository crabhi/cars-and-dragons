---
title: Ankylosaurus
type: monster
summary: 'Huge Beast (Dinosaur), Unaligned. CR 3, AC 15, HP 68. Attacks: Tail +6.'
---
### Actions
**Multiattack.** The ankylosaurus makes two Tail attacks.
**Tail.** Melee Attack Roll: +6, reach 10 ft. Hit: 9 (1d10 + 4) Bludgeoning damage. If the target is a Huge or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 6}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 15
initiative: 0
hp: 68
max_hp: 68
hp_dice: 8d12+16
speed: 30 ft.
senses: Passive Perception 11
languages: None
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Tail
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+4, type: bludgeoning}
  reach: 10
kind: Huge Beast (Dinosaur), Unaligned
```
