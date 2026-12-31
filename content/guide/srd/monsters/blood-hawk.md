---
title: Blood Hawk
type: monster
summary: 'Small Beast, Unaligned. CR 1/8, AC 12, HP 7. Attacks: Beak +4.'
---
### Traits
**Pack Tactics.** The hawk has Advantage on an attack roll against a creature if at least one of the hawk’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Beak.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Piercing damage, or 6 (1d8 + 2) Piercing damage if the target is Bloodied.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 5, mod: -3, save: -3}
ac: 12
initiative: 2
hp: 7
max_hp: 7
hp_dice: 2d6
speed: 10 ft., Fly 60 ft.
skills: Perception +6
senses: Passive Perception 16
languages: None
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Beak
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: piercing}
  - {dice: 1d8+2, type: piercing, when: if the target is Bloodied}
  reach: 5
kind: Small Beast, Unaligned
```
