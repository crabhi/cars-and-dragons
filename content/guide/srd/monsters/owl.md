---
title: Owl
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 11, HP 1. Attacks: Talons +3.'
---
### Traits
**Flyby.** The owl doesn’t provoke an Opportunity Attack when it flies out of an enemy’s reach.

### Actions
**Talons.** Melee Attack Roll: +3, reach 5 ft. Hit: 1 Slashing damage.

```yaml stats
abilities:
  str: {score: 3, mod: -4, save: -4}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 8, mod: -1, save: -1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 11
initiative: 1
hp: 1
max_hp: 1
hp_dice: 1d4-1
speed: 5 ft., Fly 60 ft.
skills: Perception +5, Stealth +5
senses: Darkvision 120 ft.; Passive Perception 15
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Talons
  kind: melee
  bonus: 3
  damage:
  - {dice: '1', type: slashing}
  reach: 5
kind: Tiny Beast, Unaligned
```
