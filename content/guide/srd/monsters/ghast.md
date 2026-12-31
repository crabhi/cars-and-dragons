---
title: Ghast
type: monster
summary: 'Medium Undead, Chaotic Evil. CR 2, AC 13, HP 36. Attacks: Bite +5, Claw +5.'
---
### Traits
**Stench.** Constitution Saving Throw: DC 10, any creature that starts its turn in a 5-foot Emanation originating from the ghast. Failure: The target has the Poisoned condition until the start of its next turn. Success: The target is immune to this ghast’s Stench for 24 hours.

### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage plus 9 (2d8) Necrotic damage.
**Claw.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage. If the target is a non-Undead creature, it is subjected to the following effect. Constitution Saving Throw: DC 10. Failure: The target has the Paralyzed condition until the end of its next turn.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 2}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 3
hp: 36
max_hp: 36
hp_dice: 8d8
speed: 30 ft.
resistances: Necrotic
immunities: Poison; Charmed, Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 10
languages: Common
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  - {dice: 2d8, type: necrotic}
  reach: 5
- name: Claw
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: slashing}
  reach: 5
save_actions:
- name: Stench
  ability: con
  dc: 10
  damage: []
  half_on_save: false
kind: Medium Undead, Chaotic Evil
```
