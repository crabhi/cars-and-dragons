---
title: Gorgon
type: monster
summary: 'Large Construct, Unaligned. CR 5, AC 19, HP 114. Attacks: Gore +8.'
---
### Actions
**Gore.** Melee Attack Roll: +8, reach 5 ft. Hit: 18 (2d12 + 5) Piercing damage. If the target is a Large or smaller creature and the gorgon moved 20+ feet straight toward it immediately before the hit, the target has the Prone condition.
**Petrifying Breath (Recharge 5–6).** Constitution Saving Throw: DC 15, each creature in a 30-foot Cone. First Failure: The target has the Restrained condition and repeats the save at the end of its next turn if it is still Restrained, ending the effect on itself on a success. Second Failure: The target has the Petrified condition instead of the Restrained condition.

### Bonus Actions
**Trample.** Dexterity Saving Throw: DC 16, one creature within 5 feet that has the Prone condition. Failure: 16 (2d10 + 5) Bludgeoning damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 20, mod: 5, save: 5}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 19
initiative: 0
hp: 114
max_hp: 114
hp_dice: 12d10+48
speed: 40 ft.
skills: Perception +7
immunities: Exhaustion, Petrified
senses: Darkvision 60 ft.; Passive Perception 17
languages: None
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Gore
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d12+5, type: piercing}
  reach: 5
save_actions:
- name: Petrifying Breath (Recharge 5–6)
  ability: con
  dc: 15
  damage: []
  half_on_save: false
- name: Trample
  ability: dex
  dc: 16
  damage:
  - {dice: 2d10+5, type: bludgeoning}
  half_on_save: true
kind: Large Construct, Unaligned
```
