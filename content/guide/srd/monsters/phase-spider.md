---
title: Phase Spider
type: monster
summary: 'Large Monstrosity, Unaligned. CR 3, AC 14, HP 45. Attacks: Bite +5.'
---
### Traits
**Ethereal Sight.** The spider can see 60 feet into the Ethereal Plane while on the Material Plane and vice versa.
**Spider Climb.** The spider can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Web Walker.** The spider ignores movement restrictions caused by webs, and the spider knows the location of any other creature in contact with the same web.

### Actions
**Multiattack.** The spider makes two Bite attacks.
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 8 (1d10 + 3) Piercing damage plus 9 (2d8) Poison damage. If this damage reduces the target to 0 Hit Points, the target becomes Stable, and it has the Poisoned condition for 1 hour. While Poisoned, the target also has the Paralyzed condition.

### Bonus Actions
**Ethereal Jaunt.** The spider teleports from the Material Plane to the Ethereal Plane or vice versa.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 14
initiative: 3
hp: 45
max_hp: 45
hp_dice: 7d10+7
speed: 30 ft., Climb 30 ft.
skills: Stealth +7
senses: Darkvision 60 ft.; Passive Perception 10
languages: None
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d10+3, type: piercing}
  - {dice: 2d8, type: poison}
  reach: 5
kind: Large Monstrosity, Unaligned
```
