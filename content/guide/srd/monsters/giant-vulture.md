---
title: Giant Vulture
type: monster
summary: 'Large Monstrosity, Neutral Evil. CR 1, AC 10, HP 25. Attacks: Gouge +4.'
---
### Traits
**Pack Tactics.** The vulture has Advantage on an attack roll against a creature if at least one of the vulture’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Gouge.** Melee Attack Roll: +4, reach 5 ft. Hit: 9 (2d6 + 2) Piercing damage, and the target has the Poisoned condition until the end of its next turn.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 10
initiative: 0
hp: 25
max_hp: 25
hp_dice: 3d10+9
speed: 10 ft., Fly 60 ft.
skills: Perception +3
resistances: Necrotic
senses: Darkvision 60 ft.; Passive Perception 13
languages: Understands Common but can’t speak
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Gouge
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d6+2, type: piercing}
  reach: 5
kind: Large Monstrosity, Neutral Evil
```
