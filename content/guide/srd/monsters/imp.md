---
title: Imp
type: monster
summary: 'Tiny Fiend (Devil), Lawful Evil. CR 1, AC 13, HP 21. Attacks: Sting +5.'
---
### Traits
**Magic Resistance.** The imp has Advantage on saving throws against spells and other magical effects.

### Actions
**Sting.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Piercing damage plus 7 (2d6) Poison damage.
**Invisibility.** The imp casts Invisibility on itself, requiring no spell components and using Charisma as the spellcasting ability.
**Shape-Shift.** The imp shape-shifts to resemble a rat (Speed 20 ft.), a raven (20 ft., Fly 60 ft.), or a spider (20 ft., Climb 20 ft.), or it returns to its true form. Its game statistics are the same in each form, except for its Speed. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 14, mod: 2, save: 2}
ac: 13
initiative: 3
hp: 21
max_hp: 21
hp_dice: 6d4+6
speed: 20 ft., Fly 40 ft.
skills: Deception +4, Insight +3, Stealth +5
resistances: Cold
immunities: Fire, Poison; Poisoned
senses: Darkvision 120 ft. (unimpeded by magical Darkness); Passive Perception 11
languages: Common, Infernal
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Sting
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: piercing}
  - {dice: 2d6, type: poison}
  reach: 5
kind: Tiny Fiend (Devil), Lawful Evil
```
