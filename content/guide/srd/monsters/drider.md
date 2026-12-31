---
title: Drider
type: monster
summary: 'Large Monstrosity, Chaotic Evil. CR 6, AC 19, HP 123. Attacks: Foreleg +7, Poison Burst +6.'
---
### Traits
**Spider Climb.** The drider can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Sunlight Sensitivity.** While in sunlight, the drider has Disadvantage on ability checks and attack rolls.
**Web Walker.** The drider ignores movement restrictions caused by webs, and the drider knows the location of any other creature in contact with the same web.

### Actions
**Multiattack.** The drider makes three attacks, using Foreleg or Poison Burst in any combination.
**Foreleg.** Melee Attack Roll: +7, reach 10 ft. Hit: 13 (2d8 + 4) Piercing damage.
**Poison Burst.** Ranged Attack Roll: +6, range 120 ft. Hit: 13 (3d6 + 3) Poison damage.

### Bonus Actions
**Magic of the Spider Queen (Recharge 5–6).** The drider casts Darkness, Faerie Fire, or Web, requiring no Material components and using Wisdom as the spellcasting ability (spell save DC 14).

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 19, mod: 4, save: 4}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 13, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 12, mod: 1, save: 1}
ac: 19
initiative: 4
hp: 123
max_hp: 123
hp_dice: 13d10+52
speed: 30 ft., Climb 30 ft.
skills: Perception +6, Stealth +10
senses: Darkvision 120 ft.; Passive Perception 16
languages: Elvish, Undercommon
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Foreleg
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+4, type: piercing}
  reach: 10
- name: Poison Burst
  kind: ranged
  bonus: 6
  damage:
  - {dice: 3d6+3, type: poison}
  range: [120, 120]
kind: Large Monstrosity, Chaotic Evil
```
