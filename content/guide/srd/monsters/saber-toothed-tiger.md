---
title: Saber-Toothed Tiger
type: monster
summary: 'Large Beast, Unaligned. CR 2, AC 13, HP 52. Attacks: Rend +6.'
---
### Traits
**Running Leap.** With a 10-foot running start, the tiger can Long Jump up to 25 feet.

### Actions
**Multiattack.** The tiger makes two Rend attacks.
**Rend.** Melee Attack Roll: +6, reach 5 ft. Hit: 11 (2d6 + 4) Slashing damage.

### Bonus Actions
**Nimble Escape.** The tiger takes the Disengage or Hide action.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 6}
  dex: {score: 17, mod: 3, save: 5}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 3
hp: 52
max_hp: 52
hp_dice: 7d10+14
speed: 40 ft.
skills: Perception +5, Stealth +7
senses: Darkvision 60 ft.; Passive Perception 15
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+4, type: slashing}
  reach: 5
kind: Large Beast, Unaligned
```
