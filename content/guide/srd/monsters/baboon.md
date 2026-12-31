---
title: Baboon
type: monster
summary: 'Small Beast, Unaligned. CR 0, AC 12, HP 3. Attacks: Bite +1.'
---
### Traits
**Pack Tactics.** The baboon has Advantage on an attack roll against a creature if at least one of the baboon’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Bite.** Melee Attack Roll: +1, reach 5 ft. Hit: 1 (1d4 − 1) Piercing damage.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 4, mod: -3, save: -3}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 3
max_hp: 3
hp_dice: 1d6
speed: 30 ft., Climb 30 ft.
senses: Passive Perception 11
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 1
  damage:
  - {dice: 1d4-1, type: piercing}
  reach: 5
kind: Small Beast, Unaligned
```
