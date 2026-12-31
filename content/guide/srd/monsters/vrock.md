---
title: Vrock
type: monster
summary: 'Large Fiend (Demon), Chaotic Evil. CR 6, AC 15, HP 152. Attacks: Shred +6.'
---
### Traits
**Demonic Restoration.** If the vrock dies outside the Abyss, its body dissolves into ichor, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Abyss.
**Magic Resistance.** The vrock has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The vrock makes two Shred attacks.
**Shred.** Melee Attack Roll: +6, reach 5 ft. Hit: 10 (2d6 + 3) Piercing damage plus 10 (3d6) Poison damage.
**Spores (Recharge 6).** Constitution Saving Throw: DC 15, each creature in a 20-foot Emanation originating from the vrock. Failure: The target has the Poisoned condition and repeats the save at the end of each of its turns, ending the effect on itself on a success. While Poisoned, the target takes 5 (1d10) Poison damage at the start of each of its turns. Emptying a flask of Holy Water on the target ends the effect early.
**Stunning Screech (1/Day).** Constitution Saving Throw: DC 15, each creature in a 20-foot Emanation originating from the vrock (demons succeed automatically). Failure: 10 (3d6) Thunder damage, and the target has the Stunned condition until the end of the vrock’s next turn.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 15, mod: 2, save: 5}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 13, mod: 1, save: 4}
  cha: {score: 8, mod: -1, save: 2}
ac: 15
initiative: 2
hp: 152
max_hp: 152
hp_dice: 16d10+64
speed: 40 ft., Fly 60 ft.
resistances: Cold, Fire, Lightning
immunities: Poison; Poisoned
senses: Darkvision 120 ft.; Passive Perception 11
languages: Abyssal; telepathy 120 ft.
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Shred
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+3, type: piercing}
  - {dice: 3d6, type: poison}
  reach: 5
save_actions:
- name: Spores (Recharge 6)
  ability: con
  dc: 15
  damage:
  - {dice: 1d10, type: poison}
  half_on_save: false
- name: Stunning Screech (1/Day)
  ability: con
  dc: 15
  damage:
  - {dice: 3d6, type: thunder}
  half_on_save: false
kind: Large Fiend (Demon), Chaotic Evil
```
