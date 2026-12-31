---
title: Mimic
type: monster
summary: 'Medium Monstrosity, Neutral. CR 2, AC 12, HP 58. Attacks: Bite +5, Pseudopod +5.'
---
### Traits
**Adhesive (Object Form Only).** The mimic adheres to anything that touches it. A Huge or smaller creature adhered to the mimic has the Grappled condition (escape DC 13). Ability checks made to escape this grapple have Disadvantage.

### Actions
**Bite.** Melee Attack Roll: +5 (with Advantage if the target is Grappled by the mimic), reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage—or 12 (2d8 + 3) Piercing damage if the target is Grappled by the mimic—plus 4 (1d8) Acid damage.
**Pseudopod.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Bludgeoning damage plus 4 (1d8) Acid damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 13). Ability checks made to escape this grapple have Disadvantage.

### Bonus Actions
**Shape-Shift.** The mimic shape-shifts to resemble a Medium or Small object while retaining its game statistics, or it returns to its true blob form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 12
initiative: 3
hp: 58
max_hp: 58
hp_dice: 9d8+18
speed: 20 ft.
skills: Stealth +5
immunities: Acid; Prone
senses: Darkvision 60 ft.; Passive Perception 11
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  - {dice: 2d8+3, type: piercing, when: if the target is Grappled by the mimic—plus 4 (1d8) Acid damage}
  - {dice: 1d8, type: acid}
  reach: 5
- name: Pseudopod
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: bludgeoning}
  - {dice: 1d8, type: acid}
  reach: 5
kind: Medium Monstrosity, Neutral
```
