---
title: Young Copper Dragon
type: monster
summary: 'Large Dragon (Metallic), Chaotic Good. CR 7, AC 17, HP 119. Attacks: Rend +7.'
---
### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Slowing Breath.
**Rend.** Melee Attack Roll: +7, reach 10 ft. Hit: 15 (2d10 + 4) Slashing damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 14, each creature in a 40-foot-long, 5-footwide Line. Failure: 40 (9d8) Acid damage. Success: Half damage.
**Slowing Breath.** Constitution Saving Throw: DC 14, each creature in a 30-foot Cone. Failure: The target can’t take Reactions; its Speed is halved; and it can take either an action or a Bonus Action on its turn, not both. This effect lasts until the end of its next turn.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 12, mod: 1, save: 4}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 13, mod: 1, save: 4}
  cha: {score: 15, mod: 2, save: 2}
ac: 17
initiative: 4
hp: 119
max_hp: 119
hp_dice: 14d10+42
speed: 40 ft., Climb 40 ft., Fly 80 ft.
skills: Deception +5, Perception +7, Stealth +4
immunities: Acid
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 17
languages: Common, Draconic
cr: 7
xp: 2900
proficiency: 3
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d10+4, type: slashing}
  reach: 10
save_actions:
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 14
  damage:
  - {dice: 9d8, type: acid}
  half_on_save: true
- name: Slowing Breath
  ability: con
  dc: 14
  damage: []
  half_on_save: false
kind: Large Dragon (Metallic), Chaotic Good
```
