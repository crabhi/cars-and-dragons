---
title: Copper Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Metallic), Chaotic Good. CR 1, AC 16, HP 22. Attacks: Rend +4.'
---
### Actions
**Rend.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (1d10 + 2) Slashing damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 11, each creature in a 20-foot-long, 5-footwide Line. Failure: 18 (4d8) Acid damage. Success: Half damage.
**Slowing Breath.** Constitution Saving Throw: DC 11, each creature in a 15-foot Cone. Failure: The target can’t take Reactions; its Speed is halved; and it can take either an action or a Bonus Action on its turn, not both. This effect lasts until the end of its next turn.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 13, mod: 1, save: 1}
ac: 16
initiative: 3
hp: 22
max_hp: 22
hp_dice: 4d8+4
speed: 30 ft., Climb 30 ft., Fly 60 ft.
skills: Perception +4, Stealth +3
immunities: Acid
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
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 11
  damage:
  - {dice: 4d8, type: acid}
  half_on_save: true
- name: Slowing Breath
  ability: con
  dc: 11
  damage: []
  half_on_save: false
kind: Medium Dragon (Metallic), Chaotic Good
```
