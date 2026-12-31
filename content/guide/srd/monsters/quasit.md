---
title: Quasit
type: monster
summary: 'Tiny Fiend (Demon), Chaotic Evil. CR 1, AC 13, HP 25. Attacks: Rend +5.'
---
### Traits
**Magic Resistance.** The quasit has Advantage on saving throws against spells and other magical effects.

### Actions
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Slashing damage, and the target has the Poisoned condition until the start of the quasit’s next turn.
**Invisibility.** The quasit casts Invisibility on itself, requiring no spell components and using Charisma as the spellcasting ability.
**Scare (1/Day).** Wisdom Saving Throw: DC 10, one creature within 20 feet. Failure: The target has the Frightened condition. At the end of each of its turns, the target repeats the save, ending the effect on itself on a success. After 1 minute, it succeeds automatically.
**Shape-Shift.** The quasit shape-shifts to resemble a bat (Speed 10 ft., Fly 40 ft.), a centipede (40 ft., Climb 40 ft.), or a toad (40 ft., Swim 40 ft.), or it returns to its true form. Its game statistics are the same in each form, except for its Speed. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 5, mod: -3, save: -3}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 13
initiative: 3
hp: 25
max_hp: 25
hp_dice: 10d4
speed: 40 ft.
skills: Stealth +5
resistances: Cold, Fire, Lightning
immunities: Poison; Poisoned
senses: Darkvision 120 ft.; Passive Perception 10
languages: Abyssal, Common
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: slashing}
  reach: 5
save_actions:
- name: Scare (1/Day)
  ability: wis
  dc: 10
  damage: []
  half_on_save: false
kind: Tiny Fiend (Demon), Chaotic Evil
```
