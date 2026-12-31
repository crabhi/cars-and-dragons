---
title: Silver Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Metallic), Lawful Good. CR None, AC 17, HP 45. Attacks: Rend +6.'
---
### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +6, reach 5 ft. Hit: 9 (1d10 + 4) Piercing damage.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 13, each creature in a 15-foot Cone. Failure: 18 (4d8) Cold damage. Success: Half damage.
**Paralyzing Breath.** Constitution Saving Throw: DC 13, each creature in a 15-foot Cone. First Failure: The target has the Incapacitated condition until the end of its next turn, when it repeats the save. Second Failure: The target has the Paralyzed condition, and it repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 2}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 15, mod: 2, save: 2}
ac: 17
initiative: 2
hp: 45
max_hp: 45
hp_dice: 6d8+18
speed: 30 ft., Fly 60 ft.
skills: Perception +4, Stealth +2
immunities: Cold
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
attacks:
- name: Rend
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+4, type: piercing}
  reach: 5
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 13
  damage:
  - {dice: 4d8, type: cold}
  half_on_save: true
- name: Paralyzing Breath
  ability: con
  dc: 13
  damage: []
  half_on_save: false
kind: Medium Dragon (Metallic), Lawful Good
```
