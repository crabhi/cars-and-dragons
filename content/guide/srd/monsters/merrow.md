---
title: Merrow
type: monster
summary: 'Large Monstrosity, Chaotic Evil. CR 2, AC 13, HP 45. Attacks: Bite +6, Claw +6, Harpoon +6.'
---
### Traits
**Amphibious.** The merrow can breathe air and water.

### Actions
**Multiattack.** The merrow makes two attacks, using Bite, Claw, or Harpoon in any combination.
**Bite.** Melee Attack Roll: +6, reach 5 ft. Hit: 6 (1d4 + 4) Piercing damage, and the target has the Poisoned condition until the end of the merrow’s next turn.
**Claw.** Melee Attack Roll: +6, reach 5 ft. Hit: 9 (2d4 + 4) Slashing damage.
**Harpoon.** Melee or Ranged Attack Roll: +6, reach 5 ft. or range 20/60 ft. Hit: 11 (2d6 + 4) Piercing damage. If the target is a Large or smaller creature, the merrow pulls the target up to 15 feet straight toward itself.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 9, mod: -1, save: -1}
ac: 13
initiative: 2
hp: 45
max_hp: 45
hp_dice: 6d10+12
speed: 10 ft., Swim 40 ft.
senses: Darkvision 60 ft.; Passive Perception 10
languages: Abyssal, Primordial (Aquan)
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d4+4, type: piercing}
  reach: 5
- name: Claw
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d4+4, type: slashing}
  reach: 5
- name: Harpoon
  kind: melee or ranged
  bonus: 6
  damage:
  - {dice: 2d6+4, type: piercing}
  reach: 5
  range: [20, 60]
kind: Large Monstrosity, Chaotic Evil
```
