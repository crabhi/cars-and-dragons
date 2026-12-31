---
title: Bugbear Stalker
type: monster
summary: 'Medium Fey (Goblinoid), Chaotic Evil. CR 3, AC 15, HP 65. Attacks: Javelin +5, Morningstar +5.'
---
### Traits
**Abduct.** The bugbear needn’t spend extra movement to move a creature it is grappling.

### Actions
**Multiattack.** The bugbear makes two Javelin or Morningstar attacks.
**Javelin.** Melee or Ranged Attack Roll: +5, reach 10 ft. or range 30/120 ft. Hit: 13 (3d6 + 3) Piercing damage.
**Morningstar.** Melee Attack Roll: +5 (with Advantage if the target is Grappled by the bugbear), reach 10 ft. Hit: 12 (2d8 + 3) Piercing damage.

### Bonus Actions
**Quick Grapple.** Dexterity Saving Throw: DC 13, one Medium or smaller creature the bugbear can see within 10 feet. Failure: The target has the Grappled condition (escape DC 13).

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 4}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 3}
  cha: {score: 11, mod: 0, save: 0}
ac: 15
initiative: 2
hp: 65
max_hp: 65
hp_dice: 10d8+20
speed: 30 ft.
skills: Stealth +6, Survival +3
gear: Chain Shirt, Javelins (6), Morningstar
senses: Darkvision 60 ft.; Passive Perception 11
languages: Common, Goblin
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Javelin
  kind: melee or ranged
  bonus: 5
  damage:
  - {dice: 3d6+3, type: piercing}
  reach: 10
  range: [30, 120]
- name: Morningstar
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d8+3, type: piercing}
  reach: 10
save_actions:
- name: Quick Grapple
  ability: dex
  dc: 13
  damage: []
  half_on_save: false
kind: Medium Fey (Goblinoid), Chaotic Evil
```
