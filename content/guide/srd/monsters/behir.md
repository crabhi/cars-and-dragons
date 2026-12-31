---
title: Behir
type: monster
summary: 'Huge Monstrosity, Neutral Evil. CR 11, AC 17, HP 168. Attacks: Bite +10.'
---
### Actions
**Multiattack.** The behir makes one Bite attack and uses Constrict.
**Bite.** Melee Attack Roll: +10, reach 10 ft. Hit: 19 (2d12 + 6) Piercing damage plus 11 (2d10) Lightning damage.
**Constrict.** Strength Saving Throw: DC 18, one Large or smaller creature the behir can see within 5 feet. Failure: 28 (5d8 + 6) Bludgeoning damage. The target has the Grappled condition (escape DC 16), and it has the Restrained condition until the grapple ends.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 16, each creature in a 90-foot-long, 5-footwide Line. Failure: 66 (12d10) Lightning damage. Success: Half damage.

### Bonus Actions
**Swallow.** Dexterity Saving Throw: DC 18, one Large or smaller creature Grappled by the behir (the behir can have only one creature swallowed at a time). Failure: The behir swallows the target, which is no longer Grappled. While swallowed, a creature has the Blinded and Restrained conditions, has Total Cover against attacks and other effects outside the behir, and takes 21 (6d6) Acid damage at the start of each of the behir’s turns. If the behir takes 30 damage or more on a single turn from the swallowed creature, the behir must succeed on a DC 14 Constitution saving throw at the end of that turn or regurgitate the creature, which falls in a space within 10 feet of the behir and has the Prone condition. If the behir dies, a swallowed creature is no longer Restrained and can escape from the corpse by using 15 feet of movement, exiting Prone.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 12, mod: 1, save: 1}
ac: 17
initiative: 3
hp: 168
max_hp: 168
hp_dice: 16d12+64
speed: 50 ft., Climb 50 ft.
skills: Perception +6, Stealth +7
immunities: Lightning
senses: Darkvision 90 ft.; Passive Perception 16
languages: Draconic
cr: 11
xp: 7200
proficiency: 4
attacks:
- name: Bite
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d12+6, type: piercing}
  - {dice: 2d10, type: lightning}
  reach: 10
save_actions:
- name: Constrict
  ability: str
  dc: 18
  damage:
  - {dice: 5d8+6, type: bludgeoning}
  half_on_save: false
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 16
  damage:
  - {dice: 12d10, type: lightning}
  half_on_save: true
- name: Swallow
  ability: dex
  dc: 18
  damage:
  - {dice: 6d6, type: acid}
  half_on_save: false
kind: Huge Monstrosity, Neutral Evil
```
