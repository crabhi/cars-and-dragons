---
title: Killer Whale
type: monster
summary: 'Huge Beast, Unaligned. CR 3, AC 12, HP 90. Attacks: Bite +6.'
---
### Traits
**Hold Breath.** The whale can hold its breath for 30 minutes.

### Actions
**Bite.** Melee Attack Roll: +6, reach 5 ft. Hit: 21 (5d6 + 4) Piercing damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 90
max_hp: 90
hp_dice: 12d12+12
speed: 5 ft., Swim 60 ft.
skills: Perception +3, Stealth +4
senses: Blindsight 120 ft.; Passive Perception 13
languages: None
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 5d6+4, type: piercing}
  reach: 5
kind: Huge Beast, Unaligned
```
