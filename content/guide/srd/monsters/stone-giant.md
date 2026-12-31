---
title: Stone Giant
type: monster
summary: 'Huge Giant, Neutral. CR 7, AC 17, HP 126. Attacks: Stone Club +9, Boulder +9.'
---
### Actions
**Multiattack.** The giant makes two attacks, using Stone Club or Boulder in any combination.
**Stone Club.** Melee Attack Roll: +9, reach 15 ft. Hit: 22 (3d10 + 6) Bludgeoning damage.
**Boulder.** Ranged Attack Roll: +9, range 60/240 ft. Hit: 15 (2d8 + 6) Bludgeoning damage. If the target is a Large or smaller creature, it has the Prone condition.

### Reactions
**Deflect Missile (Recharge 5–6).** Trigger: The giant is hit by a ranged attack roll and takes Bludgeoning, Piercing, or Slashing damage from it. Response: The giant reduces the damage it takes from the attack by 11 (1d10 + 6), and if that damage is reduced to 0, the giant can redirect some of the attack’s force. Dexterity Saving Throw: DC 17, one creature the giant can see within 60 feet. Failure: 11 (1d10 + 6) Force damage.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 15, mod: 2, save: 5}
  con: {score: 20, mod: 5, save: 8}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 4}
  cha: {score: 9, mod: -1, save: -1}
ac: 17
initiative: 5
hp: 126
max_hp: 126
hp_dice: 11d12+55
speed: 40 ft.
skills: Athletics +12, Perception +4, Stealth +5
senses: Darkvision 60 ft.; Passive Perception 14
languages: Giant
cr: 7
xp: 2900
proficiency: 3
attacks:
- name: Stone Club
  kind: melee
  bonus: 9
  damage:
  - {dice: 3d10+6, type: bludgeoning}
  reach: 15
- name: Boulder
  kind: ranged
  bonus: 9
  damage:
  - {dice: 2d8+6, type: bludgeoning}
  range: [60, 240]
kind: Huge Giant, Neutral
```
