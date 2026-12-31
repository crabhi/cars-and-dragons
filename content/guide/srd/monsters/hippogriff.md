---
title: Hippogriff
type: monster
summary: 'Large Monstrosity, Unaligned. CR 1, AC 11, HP 26. Attacks: Rend +5.'
---
### Traits
**Flyby.** The hippogriff doesn’t provoke an Opportunity Attack when it flies out of an enemy’s reach.

### Actions
**Multiattack.** The hippogriff makes two Rend attacks.
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Slashing damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 11
initiative: 1
hp: 26
max_hp: 26
hp_dice: 4d10+4
speed: 40 ft., Fly 60 ft.
skills: Perception +5
senses: Passive Perception 15
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: slashing}
  reach: 5
kind: Large Monstrosity, Unaligned
```
