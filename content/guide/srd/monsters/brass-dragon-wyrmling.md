---
title: Brass Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Metallic), Chaotic Good. CR 1, AC 15, HP 22. Attacks: Rend +4.'
---
### Actions
**Rend.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (1d10 + 2) Slashing damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 11, each creature in a 20-foot-long, 5-footwide Line. Failure: 14 (4d6) Fire damage. Success: Half damage.
**Sleep Breath.** Constitution Saving Throw: DC 11, each creature in a 15-foot Cone. Failure: The target has the Incapacitated condition until the end of its next turn, at which point it repeats the save. Second Failure: The target has the Unconscious condition for 1 minute. This effect ends for the target if it takes damage or a creature within 5 feet of it takes an action to wake it.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 10, mod: 0, save: 2}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 13, mod: 1, save: 1}
ac: 15
initiative: 2
hp: 22
max_hp: 22
hp_dice: 4d8+4
speed: 30 ft., Burrow 15 ft., Fly 60 ft.
skills: Perception +4, Stealth +2
immunities: Fire
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d10+2, type: slashing}
  reach: 5
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 11
  damage:
  - {dice: 4d6, type: fire}
  half_on_save: true
- name: Sleep Breath
  ability: con
  dc: 11
  damage: []
  half_on_save: false
kind: Medium Dragon (Metallic), Chaotic Good
```
