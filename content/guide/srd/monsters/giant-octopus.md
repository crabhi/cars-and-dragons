---
title: Giant Octopus
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 11, HP 45. Attacks: Tentacles +5.'
---
### Traits
**Water Breathing.** The octopus can breathe only underwater. It can hold its breath for 1 hour outside water.

### Actions
**Tentacles.** Melee Attack Roll: +5, reach 10 ft. Hit: 10 (2d6 + 3) Bludgeoning damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 13) from all eight tentacles. While Grappled, the target has the Restrained condition.

### Reactions
**Ink Cloud (1/Day).** Trigger: The octopus takes damage while underwater. Response: The octopus releases ink that fills a 10-foot Cube centered on itself, and the octopus moves up to its Swim Speed. The Cube is Heavily Obscured for 1 minute or until a strong current or similar effect disperses the ink.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 11
initiative: 1
hp: 45
max_hp: 45
hp_dice: 7d10+7
speed: 10 ft., Swim 60 ft.
skills: Perception +4, Stealth +5
senses: Darkvision 60 ft.; Passive Perception 14
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Tentacles
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: bludgeoning}
  reach: 10
kind: Large Beast, Unaligned
```
