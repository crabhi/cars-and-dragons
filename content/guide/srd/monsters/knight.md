---
title: Knight
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 3, AC 18, HP 52. Attacks: Greatsword +5, Heavy Crossbow +2.'
---
### Actions
**Multiattack.** The knight makes two attacks, using Greatsword or Heavy Crossbow in any combination.
**Greatsword.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage plus 4 (1d8) Radiant damage.
**Heavy Crossbow.** Ranged Attack Roll: +2, range 100/400 ft. Hit: 11 (2d10) Piercing damage plus 4 (1d8) Radiant damage.

### Reactions
**Parry.** Trigger: The knight is hit by a melee attack roll while holding a weapon. Response: The knight adds 2 to its AC against that attack, possibly causing it to miss.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 14, mod: 2, save: 4}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 15, mod: 2, save: 2}
ac: 18
initiative: 0
hp: 52
max_hp: 52
hp_dice: 8d8+16
speed: 30 ft.
immunities: Frightened
gear: Greatsword, Heavy Crossbow, Plate Armor
senses: Passive Perception 10
languages: Common plus one other language
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Greatsword
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: slashing}
  - {dice: 1d8, type: radiant}
  reach: 5
- name: Heavy Crossbow
  kind: ranged
  bonus: 2
  damage:
  - {dice: 2d10, type: piercing}
  - {dice: 1d8, type: radiant}
  range: [100, 400]
kind: Medium or Small Humanoid, Neutral
```
