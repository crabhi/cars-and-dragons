---
title: Giant Ape
type: monster
summary: 'Huge Beast, Unaligned. CR 7, AC 12, HP 168. Attacks: Fist +9.'
---
### Actions
**Multiattack.** The ape makes two Fist attacks.
**Fist.** Melee Attack Roll: +9, reach 10 ft. Hit: 22 (3d10 + 6) Bludgeoning damage.
**Boulder Toss (Recharge 6).** The ape hurls a boulder at a point it can see within 90 feet. Dexterity Saving Throw: DC 17, each creature in a 5-foot-radius Sphere centered on that point. Failure: 24 (7d6) Bludgeoning damage. If the target is a Large or smaller creature, it has the Prone condition. Success: Half damage only.

### Bonus Actions
**Leap.** The ape jumps up to 30 feet by spending 10 feet of movement.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 7, mod: -2, save: -2}
ac: 12
initiative: 5
hp: 168
max_hp: 168
hp_dice: 16d12+64
speed: 40 ft., Climb 40 ft.
skills: Athletics +9, Perception +4, Survival +4
senses: Passive Perception 14
languages: None
cr: 7
xp: 2900
proficiency: 3
attacks:
- name: Fist
  kind: melee
  bonus: 9
  damage:
  - {dice: 3d10+6, type: bludgeoning}
  reach: 10
kind: Huge Beast, Unaligned
```
