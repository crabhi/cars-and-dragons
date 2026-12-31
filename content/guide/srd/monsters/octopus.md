---
title: Octopus
type: monster
summary: 'Small Beast, Unaligned. CR 0, AC 12, HP 3. Attacks: Tentacles +4.'
---
### Traits
**Compression.** The octopus can move through a space as narrow as 1 inch without expending extra movement to do so.
**Water Breathing.** The octopus can breathe only underwater.

### Actions
**Tentacles.** Melee Attack Roll: +4, reach 5 ft. Hit: 1 Bludgeoning damage.

### Reactions
**Ink Cloud (1/Day).** Trigger: A creature ends its turn within 5 feet of the octopus while underwater. Response: The octopus releases ink that fills a 5-foot Cube centered on itself, and the octopus moves up to its Swim Speed. The Cube is Heavily Obscured for 1 minute or until a strong current or similar effect disperses the ink.

```yaml stats
abilities:
  str: {score: 4, mod: -3, save: -3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 12
initiative: 2
hp: 3
max_hp: 3
hp_dice: 1d6
speed: 5 ft., Swim 30 ft.
skills: Perception +2, Stealth +6
senses: Darkvision 30 ft.; Passive Perception 12
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Tentacles
  kind: melee
  bonus: 4
  damage:
  - {dice: '1', type: bludgeoning}
  reach: 5
kind: Small Beast, Unaligned
```
