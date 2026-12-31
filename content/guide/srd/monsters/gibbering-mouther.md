---
title: Gibbering Mouther
type: monster
summary: 'Medium Aberration, Chaotic Neutral. CR 2, AC 9, HP 52. Attacks: Bite +2.'
---
### Traits
**Aberrant Ground.** The ground in a 10-foot Emanation originating from the mouther is Difficult Terrain.
**Gibbering.** The mouther babbles incoherently while it doesn’t have the Incapacitated condition. Wisdom Saving Throw: DC 10, any creature that starts its turn within 20 feet of the mouther while it is babbling. Failure: The target rolls 1d8 to determine what it does during the current turn:
**1–4.** The target does nothing.
**5–6.** The target takes no action or Bonus Action and uses all its movement to move in a random direction.
**7–8.** The target makes a melee attack against a randomly determined creature within its reach or does nothing if it can’t make such an attack.

### Actions
**Bite.** Melee Attack Roll: +2, reach 5 ft. Hit: 7 (2d6) Piercing damage. If the target is a Medium or smaller creature, it has the Prone condition. The target dies if it is reduced to 0 Hit Points by this attack. Its body is then absorbed into the mouther, leaving only equipment behind.
**Blinding Spittle (Recharge 5–6).** Dexterity Saving Throw: DC 10, each creature in a 10-foot-radius Sphere centered on a point within 30 feet. Failure: 7 (2d6) Radiant damage, and the target has the Blinded condition until the end of the mouther’s next turn.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 9
initiative: -1
hp: 52
max_hp: 52
hp_dice: 7d8+21
speed: 20 ft., Swim 20 ft.
immunities: Prone
senses: Darkvision 60 ft.; Passive Perception 10
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 2
  damage:
  - {dice: 2d6, type: piercing}
  reach: 5
save_actions:
- name: Blinding Spittle (Recharge 5–6)
  ability: dex
  dc: 10
  damage:
  - {dice: 2d6, type: radiant}
  half_on_save: false
kind: Medium Aberration, Chaotic Neutral
```
