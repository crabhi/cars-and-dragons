---
title: Hell Hound
type: monster
summary: 'Medium Fiend, Lawful Evil. CR 3, AC 15, HP 58. Attacks: Bite +5.'
---
### Traits
**Pack Tactics.** The hound has Advantage on an attack roll against a creature if at least one of the hound’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Multiattack.** The hound makes two Bite attacks.
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage plus 3 (1d6) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 12, each creature in a 15-foot Cone. Failure: 17 (5d6) Fire damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 15
initiative: 1
hp: 58
max_hp: 58
hp_dice: 9d8+18
speed: 50 ft.
skills: Perception +5
immunities: Fire
senses: Darkvision 60 ft.; Passive Perception 15
languages: Understands Infernal but can’t speak
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  - {dice: 1d6, type: fire}
  reach: 5
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 12
  damage:
  - {dice: 5d6, type: fire}
  half_on_save: true
kind: Medium Fiend, Lawful Evil
```
