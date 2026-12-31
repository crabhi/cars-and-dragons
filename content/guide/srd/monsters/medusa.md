---
title: Medusa
type: monster
summary: 'Medium Monstrosity, Lawful Evil. CR 6, AC 15, HP 127. Attacks: Claw +6, Snake Hair +6, Poison Ray +5.'
---
### Actions
**Multiattack.** The medusa makes two Claw attacks and one Snake Hair attack, or it makes three Poison Ray attacks.
**Claw.** Melee Attack Roll: +6, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage.
**Snake Hair.** Melee Attack Roll: +6, reach 5 ft. Hit: 5 (1d4 + 3) Piercing damage plus 14 (4d6) Poison damage.
**Poison Ray.** Ranged Attack Roll: +5, range 150 ft. Hit: 11 (2d8 + 2) Poison damage.

### Bonus Actions
**Petrifying Gaze (Recharge 5–6).** Constitution Saving Throw: DC 13, each creature in a 30-foot Cone. If the medusa sees its reflection in the Cone, the medusa must make this save. First Failure: The target has the Restrained condition and repeats the save at the end of its next turn if it is still Restrained, ending the effect on itself on a success. Second Failure: The target has the Petrified condition instead of the Restrained condition.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 13, mod: 1, save: 4}
  cha: {score: 15, mod: 2, save: 2}
ac: 15
initiative: 6
hp: 127
max_hp: 127
hp_dice: 17d8+51
speed: 30 ft.
skills: Deception +5, Perception +4, Stealth +6
senses: Darkvision 150 ft.; Passive Perception 14
languages: Common plus one other language
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Claw
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+3, type: slashing}
  reach: 5
- name: Snake Hair
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d4+3, type: piercing}
  - {dice: 4d6, type: poison}
  reach: 5
- name: Poison Ray
  kind: ranged
  bonus: 5
  damage:
  - {dice: 2d8+2, type: poison}
  range: [150, 150]
save_actions:
- name: Petrifying Gaze (Recharge 5–6)
  ability: con
  dc: 13
  damage: []
  half_on_save: false
kind: Medium Monstrosity, Lawful Evil
```
