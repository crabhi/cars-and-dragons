---
title: Panther
type: monster
summary: 'Medium Beast, Unaligned. CR 1/4, AC 13, HP 13. Attacks: Rend +5.'
---
### Actions
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Slashing damage.

### Bonus Actions
**Nimble Escape.** The panther takes the Disengage or Hide action.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 7, mod: -2, save: -2}
ac: 13
initiative: 3
hp: 13
max_hp: 13
hp_dice: 3d8
speed: 50 ft., Climb 40 ft.
skills: Perception +4, Stealth +7
senses: Darkvision 60 ft.; Passive Perception 14
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: slashing}
  reach: 5
kind: Medium Beast, Unaligned
```
