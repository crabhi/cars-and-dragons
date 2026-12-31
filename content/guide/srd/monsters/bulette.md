---
title: Bulette
type: monster
summary: 'Large Monstrosity, Unaligned. CR 5, AC 17, HP 94. Attacks: Bite +7.'
---
### Actions
**Multiattack.** The bulette makes two Bite attacks.
**Bite.** Melee Attack Roll: +7, reach 5 ft. Hit: 17 (2d12 + 4) Piercing damage.
**Deadly Leap.** The bulette spends 5 feet of movement to jump to a space within 15 feet that contains one or more Large or smaller creatures. Dexterity Saving Throw: DC 15, each creature in the bulette’s destination space. Failure: 19 (3d12) Bludgeoning damage, and the target has the Prone condition. Success: Half damage, and the target is pushed 5 feet straight away from the bulette.

### Bonus Actions
**Leap.** The bulette jumps up to 30 feet by spending 10 feet of movement.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 17
initiative: 0
hp: 94
max_hp: 94
hp_dice: 9d10+45
speed: 40 ft., Burrow 40 ft.
skills: Perception +6
senses: Darkvision 60 ft., Tremorsense 120 ft.; Passive Perception 16
languages: None
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d12+4, type: piercing}
  reach: 5
kind: Large Monstrosity, Unaligned
```
