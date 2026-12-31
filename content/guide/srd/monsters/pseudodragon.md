---
title: Pseudodragon
type: monster
summary: 'Tiny Dragon, Neutral Good. CR 1/4, AC 14, HP 10. Attacks: Bite +4.'
---
### Traits
**Magic Resistance.** The pseudodragon has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The pseudodragon makes two Bite attacks.
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Piercing damage.
**Sting.** Constitution Saving Throw: DC 12, one creature the pseudodragon can see within 5 feet. Failure: 5 (2d4) Poison damage, and the target has the Poisoned condition for 1 hour. Failure by 5 or More: While Poisoned, the target also has the Unconscious condition, which ends early if the target takes damage or a creature within 5 feet of it takes an action to wake it.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 10, mod: 0, save: 0}
ac: 14
initiative: 2
hp: 10
max_hp: 10
hp_dice: 3d4+3
speed: 15 ft., Fly 60 ft.
skills: Perception +5, Stealth +4
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 15
languages: Understands Common and Draconic but can’t speak
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: piercing}
  reach: 5
save_actions:
- name: Sting
  ability: con
  dc: 12
  damage:
  - {dice: 2d4, type: poison}
  half_on_save: false
kind: Tiny Dragon, Neutral Good
```
