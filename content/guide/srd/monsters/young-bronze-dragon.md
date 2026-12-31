---
title: Young Bronze Dragon
type: monster
summary: 'Large Dragon (Metallic), Lawful Good. CR 8, AC 17, HP 142. Attacks: Rend +8.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Repulsion Breath.
**Rend.** Melee Attack Roll: +8, reach 10 ft. Hit: 16 (2d10 + 5) Slashing damage.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 15, each creature in a 60-foot-long, 5-footwide Line. Failure: 49 (9d10) Lightning damage. Success: Half damage.
**Repulsion Breath.** Strength Saving Throw: DC 15, each creature in a 30-foot Cone. Failure: The target is pushed up to 40 feet straight away from the dragon and has the Prone condition.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 10, mod: 0, save: 3}
  con: {score: 19, mod: 4, save: 4}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 13, mod: 1, save: 4}
  cha: {score: 17, mod: 3, save: 3}
ac: 17
initiative: 3
hp: 142
max_hp: 142
hp_dice: 15d10+60
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Insight +4, Perception +7, Stealth +3
immunities: Lightning
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 17
languages: Common, Draconic
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Rend
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d10+5, type: slashing}
  reach: 10
save_actions:
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 15
  damage:
  - {dice: 9d10, type: lightning}
  half_on_save: true
- name: Repulsion Breath
  ability: str
  dc: 15
  damage: []
  half_on_save: false
kind: Large Dragon (Metallic), Lawful Good
```
