---
title: Frost Giant
type: monster
summary: 'Huge Giant, Neutral Evil. CR 8, AC 15, HP 149. Attacks: Frost Axe +9, Great Bow +9.'
---
### Actions
**Multiattack.** The giant makes two attacks, using Frost Axe or Great Bow in any combination.
**Frost Axe.** Melee Attack Roll: +9, reach 10 ft. Hit: 19 (2d12 + 6) Slashing damage plus 9 (2d8) Cold damage.
**Great Bow.** Ranged Attack Roll: +9, range 150/600 ft. Hit: 17 (2d10 + 6) Piercing damage plus 7 (2d6) Cold damage, and the target’s Speed decreases by 10 feet until the end of its next turn.

### Bonus Actions
**War Cry (Recharge 5–6).** The giant or one creature of its choice that can see or hear it gains 16 (2d10 + 5) Temporary Hit Points and has Advantage on attack rolls until the start of the giant’s next turn.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 21, mod: 5, save: 8}
  int: {score: 9, mod: -1, save: -1}
  wis: {score: 10, mod: 0, save: 3}
  cha: {score: 12, mod: 1, save: 4}
ac: 15
initiative: 2
hp: 149
max_hp: 149
hp_dice: 13d12+65
speed: 40 ft.
skills: Athletics +9, Perception +3
immunities: Cold
senses: Passive Perception 13
languages: Giant
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Frost Axe
  kind: melee
  bonus: 9
  damage:
  - {dice: 2d12+6, type: slashing}
  - {dice: 2d8, type: cold}
  reach: 10
- name: Great Bow
  kind: ranged
  bonus: 9
  damage:
  - {dice: 2d10+6, type: piercing}
  - {dice: 2d6, type: cold}
  range: [150, 600]
kind: Huge Giant, Neutral Evil
```
