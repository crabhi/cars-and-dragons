---
title: Blink Dog
type: monster
summary: 'Medium Fey, Lawful Good. CR 1/4, AC 13, HP 22. Attacks: Bite +5.'
---
### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Piercing damage.

### Bonus Actions
**Teleport (Recharge 4–6).** The dog teleports up to 40 feet to an unoccupied space it can see.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 11, mod: 0, save: 0}
ac: 13
initiative: 3
hp: 22
max_hp: 22
hp_dice: 4d8+4
speed: 40 ft.
skills: Perception +5, Stealth +5
senses: Darkvision 60 ft.; Passive Perception 15
languages: Blink Dog; understands Elvish and Sylvan but can’t speak them
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: piercing}
  reach: 5
kind: Medium Fey, Lawful Good
```
