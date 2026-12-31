---
title: Cat
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 12, HP 2. Attacks: Scratch +4.'
---
### Traits
**Jumper.** The cat’s jump distance is determined using its Dexterity rather than its Strength.

### Actions
**Scratch.** Melee Attack Roll: +4, reach 5 ft. Hit: 1 Slashing damage.

```yaml stats
abilities:
  str: {score: 3, mod: -4, save: -4}
  dex: {score: 15, mod: 2, save: 4}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 2
max_hp: 2
hp_dice: 1d4
speed: 40 ft., Climb 40 ft.
skills: Perception +3, Stealth +4
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Scratch
  kind: melee
  bonus: 4
  damage:
  - {dice: '1', type: slashing}
  reach: 5
kind: Tiny Beast, Unaligned
```
