---
title: Succubus
type: monster
summary: 'Medium Fiend, Neutral Evil. CR 4, AC 15, HP 71. Attacks: Fiendish Touch +7.'
---
### Traits
**Incubus Form.** When the succubus finishes a Long Rest, it can shape-shift into an Incubus, using that stat block instead of this one.

### Actions
**Multiattack.** The succubus makes one Fiendish Touch attack and uses Charm or Draining Kiss.
**Fiendish Touch.** Melee Attack Roll: +7, reach 5 ft. Hit: 16 (2d10 + 5) Psychic damage.
**Charm.** The succubus casts Dominate Person (level 8 version), requiring no spell components and using Charisma as the spellcasting ability (spell save DC 15).
**Draining Kiss.** Constitution Saving Throw: DC 15, one creature Charmed by the succubus within 5 feet. Failure: 13 (3d8) Psychic damage. Success: Half damage. Failure or Success: The target’s Hit Point maximum decreases by an amount equal to the damage taken.

### Bonus Actions
**Shape-Shift.** The succubus shape-shifts into a Medium or Small Humanoid, or it returns to its true form. Its game statistics are the same in each form, except its Fly Speed is available only in its true form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 15, mod: 2, save: 2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 20, mod: 5, save: 5}
ac: 15
initiative: 3
hp: 71
max_hp: 71
hp_dice: 13d8+13
speed: 30 ft., Fly 60 ft.
skills: Deception +9, Insight +5, Perception +5, Persuasion +9, Stealth +7
resistances: Cold, Fire, Poison, Psychic
senses: Darkvision 60 ft.; Passive Perception 15
languages: Abyssal, Common, Infernal; telepathy 60 ft.
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Fiendish Touch
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d10+5, type: psychic}
  reach: 5
save_actions:
- name: Draining Kiss
  ability: con
  dc: 15
  damage:
  - {dice: 3d8, type: psychic}
  half_on_save: true
kind: Medium Fiend, Neutral Evil
```
