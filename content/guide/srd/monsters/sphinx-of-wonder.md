---
title: Sphinx of Wonder
type: monster
summary: 'Tiny Celestial, Lawful Good. CR 1, AC 13, HP 24. Attacks: Rend +5.'
---
### Traits
**Magic Resistance.** The sphinx has Advantage on saving throws against spells and other magical effects.

### Actions
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Slashing damage plus 7 (2d6) Radiant damage.

### Reactions
**Burst of Ingenuity (2/Day).** Trigger: The sphinx or another creature within 30 feet makes an ability check or a saving throw. Response: The sphinx adds 2 to the roll.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 15, mod: 2, save: 2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 11, mod: 0, save: 0}
ac: 13
initiative: 3
hp: 24
max_hp: 24
hp_dice: 7d4+7
speed: 20 ft., Fly 40 ft.
skills: Arcana +4, Religion +4, Stealth +5
resistances: Necrotic, Psychic, Radiant
senses: Darkvision 60 ft.; Passive Perception 11
languages: Celestial, Common
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: slashing}
  - {dice: 2d6, type: radiant}
  reach: 5
kind: Tiny Celestial, Lawful Good
```
