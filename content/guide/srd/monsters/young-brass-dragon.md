---
title: Young Brass Dragon
type: monster
summary: 'Large Dragon (Metallic), Chaotic Good. CR 6, AC 17, HP 110. Attacks: Rend +7.'
---
### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace two attacks with a use of Sleep Breath.
**Rend.** Melee Attack Roll: +7, reach 10 ft. Hit: 15 (2d10 + 4) Slashing damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 14, each creature in a 40-foot-long, 5-footwide Line. Failure: 38 (11d6) Fire damage. Success: Half damage.
**Sleep Breath.** Constitution Saving Throw: DC 14, each creature in a 30-foot Cone. Failure: The target has the Incapacitated condition until the end of its next turn, at which point it repeats the save. Second Failure: The target has the Unconscious condition for 1 minute. This effect ends for the target if it takes damage or a creature within 5 feet of it takes an action to wake it.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 3}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 11, mod: 0, save: 3}
  cha: {score: 15, mod: 2, save: 2}
ac: 17
initiative: 3
hp: 110
max_hp: 110
hp_dice: 13d10+39
speed: 40 ft., Burrow 20 ft., Fly 80 ft.
skills: Perception +6, Persuasion +5, Stealth +3
immunities: Fire
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 16
languages: Common, Draconic
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d10+4, type: slashing}
  reach: 10
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 14
  damage:
  - {dice: 11d6, type: fire}
  half_on_save: true
- name: Sleep Breath
  ability: con
  dc: 14
  damage: []
  half_on_save: false
kind: Large Dragon (Metallic), Chaotic Good
```
