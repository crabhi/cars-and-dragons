---
title: Giant Seahorse
type: monster
summary: 'Large Beast, Unaligned. CR 1/2, AC 14, HP 16. Attacks: Ram +4.'
---
### Traits
**Water Breathing.** The seahorse can breathe only underwater.

### Actions
**Ram.** Melee Attack Roll: +4, reach 5 ft. Hit: 9 (2d6 + 2) Bludgeoning damage, or 11 (2d8 + 2) Bludgeoning damage if the seahorse moved 20+ feet straight toward the target immediately before the hit.

### Bonus Actions
**Bubble Dash.** While underwater, the seahorse moves up to half its Swim Speed without provoking Opportunity Attacks.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 5, mod: -3, save: -3}
ac: 14
initiative: 1
hp: 16
max_hp: 16
hp_dice: 3d10
speed: 5 ft., Swim 40 ft.
senses: Passive Perception 11
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Ram
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d6+2, type: bludgeoning}
  - {dice: 2d8+2, type: bludgeoning, when: if the seahorse moved 20+ feet straight toward the target immediately before the hit}
  reach: 5
kind: Large Beast, Unaligned
```
