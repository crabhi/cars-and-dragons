---
title: Gray Ooze
type: monster
summary: 'Medium Ooze, Unaligned. CR 1/2, AC 9, HP 22. Attacks: Pseudopod +3.'
---
### Traits
**Amorphous.** The ooze can move through a space as narrow as 1 inch without expending extra movement to do so.
**Corrosive Form.** Nonmagical ammunition is destroyed immediately after hitting the ooze and dealing any damage. Any nonmagical weapon takes a cumulative −1 penalty to attack rolls immediately after dealing damage to the ooze and coming into contact with it. The weapon is destroyed if the penalty reaches −5. The penalty can be removed by casting the Mending spell on the weapon. The ooze can eat through 2-inch-thick, nonmagical metal or wood in 1 round.

### Actions
**Pseudopod.** Melee Attack Roll: +3, reach 5 ft. Hit: 10 (2d8 + 1) Acid damage. Nonmagical armor worn by the target takes a −1 penalty to the AC it offers. The armor is destroyed if the penalty reduces its AC to 10. The penalty can be removed by casting the Mending spell on the armor.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 6, mod: -2, save: -2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 6, mod: -2, save: -2}
  cha: {score: 2, mod: -4, save: -4}
ac: 9
initiative: -2
hp: 22
max_hp: 22
hp_dice: 3d8+9
speed: 10 ft., Climb 10 ft.
skills: Stealth +2
resistances: Acid, Cold, Fire
immunities: Blinded, Charmed, Deafened, Exhaustion, Frightened, Grappled, Prone, Restrained
senses: Blindsight 60 ft.; Passive Perception 8
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Pseudopod
  kind: melee
  bonus: 3
  damage:
  - {dice: 2d8+1, type: acid}
  reach: 5
kind: Medium Ooze, Unaligned
```
