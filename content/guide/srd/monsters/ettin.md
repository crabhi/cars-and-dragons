---
title: Ettin
type: monster
summary: 'Large Giant, Chaotic Evil. CR 4, AC 12, HP 85. Attacks: Battleaxe +7, Morningstar +7.'
---
### Actions
**Multiattack.** The ettin makes one Battleaxe attack and one Morningstar attack.
**Battleaxe.** Melee Attack Roll: +7, reach 5 ft. Hit: 14 (2d8 + 5) Slashing damage. If the target is a Large or smaller creature, it has the Prone condition.
**Morningstar.** Melee Attack Roll: +7, reach 5 ft. Hit: 14 (2d8 + 5) Piercing damage, and the target has Disadvantage on the next attack roll it makes before the end of its next turn.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 8, mod: -1, save: -1}
ac: 12
initiative: -1
hp: 85
max_hp: 85
hp_dice: 10d10+30
speed: 40 ft.
skills: Perception +4
immunities: Blinded, Charmed, Deafened, Frightened, Stunned, Unconscious
gear: Battleaxe, Morningstar
senses: Darkvision 60 ft.; Passive Perception 14
languages: Giant
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Battleaxe
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+5, type: slashing}
  reach: 5
- name: Morningstar
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+5, type: piercing}
  reach: 5
kind: Large Giant, Chaotic Evil
```
