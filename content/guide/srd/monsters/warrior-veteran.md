---
title: Warrior Veteran
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 3, AC 17, HP 65. Attacks: Greatsword +5, Heavy Crossbow +3.'
---
### Actions
**Multiattack.** The warrior makes two Greatsword or Heavy Crossbow attacks.
**Greatsword.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage.
**Heavy Crossbow.** Ranged Attack Roll: +3, range 100/400 ft. Hit: 12 (2d10 + 1) Piercing damage.

### Reactions
**Parry.** Trigger: The warrior is hit by a melee attack roll while holding a weapon. Response: The warrior adds 2 to its AC against that attack, possibly causing it to miss.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 17
initiative: 3
hp: 65
max_hp: 65
hp_dice: 10d8+20
speed: 30 ft.
skills: Athletics +5, Perception +2
gear: Greatsword, Heavy Crossbow, Splint Armor
senses: Passive Perception 12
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
  reach: 5
- name: Heavy Crossbow
  kind: ranged
  bonus: 3
  damage:
  - {dice: 2d10+1, type: piercing}
  range: [100, 400]
kind: Medium or Small Humanoid, Neutral
```
