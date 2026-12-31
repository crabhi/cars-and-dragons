---
title: Bugbear Warrior
type: monster
summary: 'Medium Fey (Goblinoid), Chaotic Evil. CR 1, AC 14, HP 33. Attacks: Grab +4, Light Hammer +4.'
---
### Traits
**Abduct.** The bugbear needn’t spend extra movement to move a creature it is grappling.

### Actions
**Grab.** Melee Attack Roll: +4, reach 10 ft. Hit: 9 (2d6 + 2) Bludgeoning damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 12).
**Light Hammer.** Melee or Ranged Attack Roll: +4 (with Advantage if the target is Grappled by the bugbear), reach 10 ft. or range 20/60 ft. Hit: 9 (3d4 + 2) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 9, mod: -1, save: -1}
ac: 14
initiative: 2
hp: 33
max_hp: 33
hp_dice: 6d8+6
speed: 30 ft.
skills: Stealth +6, Survival +2
gear: Hide Armor, Light Hammers (3)
senses: Darkvision 60 ft.; Passive Perception 10
languages: Common, Goblin
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Grab
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d6+2, type: bludgeoning}
  reach: 10
- name: Light Hammer
  kind: melee or ranged
  bonus: 4
  damage:
  - {dice: 3d4+2, type: bludgeoning}
  reach: 10
  range: [20, 60]
kind: Medium Fey (Goblinoid), Chaotic Evil
```
