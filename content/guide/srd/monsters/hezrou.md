---
title: Hezrou
type: monster
summary: 'Large Fiend (Demon), Chaotic Evil. CR 8, AC 18, HP 157. Attacks: Rend +7.'
---
### Traits
**Demonic Restoration.** If the hezrou dies outside the Abyss, its body dissolves into ichor, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Abyss.
**Magic Resistance.** The hezrou has Advantage on saving throws against spells and other magical effects.
**Stench.** Constitution Saving Throw: DC 16, any creature that starts its turn in a 10-foot Emanation originating from the hezrou. Failure: The target has the Poisoned condition until the start of its next turn.

### Actions
**Multiattack.** The hezrou makes three Rend attacks.
**Rend.** Melee Attack Roll: +7, reach 5 ft. Hit: 6 (1d4 + 4) Slashing damage plus 9 (2d8) Poison damage.

### Bonus Actions
**Leap.** The hezrou jumps up to 30 feet by spending 10 feet of movement.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 7}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 20, mod: 5, save: 8}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 12, mod: 1, save: 4}
  cha: {score: 13, mod: 1, save: 1}
ac: 18
initiative: 6
hp: 157
max_hp: 157
hp_dice: 15d10+75
speed: 30 ft.
resistances: Cold, Fire, Lightning
immunities: Poison; Poisoned
senses: Darkvision 120 ft.; Passive Perception 11
languages: Abyssal; telepathy 120 ft.
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d4+4, type: slashing}
  - {dice: 2d8, type: poison}
  reach: 5
save_actions:
- name: Stench
  ability: con
  dc: 16
  damage: []
  half_on_save: false
kind: Large Fiend (Demon), Chaotic Evil
```
