---
title: Satyr
type: monster
summary: 'Medium Fey, Chaotic Neutral. CR 1/2, AC 13, HP 31. Attacks: Hooves +5.'
---
### Traits
**Magic Resistance.** The satyr has Advantage on saving throws against spells and other magical effects.

### Actions
**Hooves.** Melee Attack Roll: +5, reach 5 ft. Hit: 5 (1d4 + 3) Bludgeoning damage. If the target is a Medium or smaller creature, the satyr pushes the target up to 10 feet straight away from itself.
**Mockery.** Wisdom Saving Throw: DC 12, one creature the satyr can see within 90 feet. Failure: 5 (1d6 + 2) Psychic damage.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 14, mod: 2, save: 2}
ac: 13
initiative: 3
hp: 31
max_hp: 31
hp_dice: 7d8
speed: 40 ft.
skills: Perception +2, Performance +6, Stealth +5
senses: Passive Perception 12
languages: Common, Elvish, Sylvan
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Hooves
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d4+3, type: bludgeoning}
  reach: 5
save_actions:
- name: Mockery
  ability: wis
  dc: 12
  damage:
  - {dice: 1d6+2, type: psychic}
  half_on_save: false
kind: Medium Fey, Chaotic Neutral
```
