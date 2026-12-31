---
title: Young Silver Dragon
type: monster
summary: 'Large Dragon (Metallic), Lawful Good. CR 9, AC 18, HP 168. Attacks: Rend +10.'
---
### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Paralyzing Breath.
**Rend.** Melee Attack Roll: +10, reach 10 ft. Hit: 15 (2d8 + 6) Slashing damage.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 17, each creature in a 30-foot Cone. Failure:
49 (11d8) Cold damage. Success: Half damage.
**Paralyzing Breath.** Constitution Saving Throw: DC 17, each creature in a 30-foot Cone. First Failure: The target has the Incapacitated condition until the end of its next turn, when it repeats the save. Second Failure: The target has the Paralyzed condition, and it repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 10, mod: 0, save: 4}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 11, mod: 0, save: 4}
  cha: {score: 19, mod: 4, save: 4}
ac: 18
initiative: 4
hp: 168
max_hp: 168
hp_dice: 16d10+80
speed: 40 ft., Fly 80 ft.
skills: History +6, Perception +8, Stealth +4
immunities: Cold
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 18
languages: Common, Draconic
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Rend
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d8+6, type: slashing}
  reach: 10
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 17
  damage:
  - {dice: 11d8, type: cold}
  half_on_save: true
- name: Paralyzing Breath
  ability: con
  dc: 17
  damage: []
  half_on_save: false
kind: Large Dragon (Metallic), Lawful Good
```
