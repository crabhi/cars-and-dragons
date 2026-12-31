---
title: Cloaker
type: monster
summary: 'Large Aberration, Chaotic Neutral. CR 8, AC 14, HP 91. Attacks: Attach +6, Tail +6.'
---
### Traits
**Light Sensitivity.** While in Bright Light, the cloaker has Disadvantage on attack rolls.

### Actions
**Multiattack.** The cloaker makes one Attach attack and two Tail attacks.
**Attach.** Melee Attack Roll: +6, reach 5 ft. Hit: 13 (3d6 + 3) Piercing damage. If the target is a Large or smaller creature, the cloaker attaches to it. While the cloaker is attached, the target has the Blinded condition, and the cloaker can’t make Attach attacks against other targets. In addition, the cloaker halves the damage it takes (round down), and the target takes the same amount of damage. The cloaker can detach itself by spending 5 feet of movement. The target or a creature within 5 feet of it can take an action to try to detach the cloaker, doing so by succeeding on a DC 14 Strength (Athletics) check.
**Tail.** Melee Attack Roll: +6, reach 10 ft. Hit: 8 (1d10 + 3) Slashing damage.

### Bonus Actions
**Moan.** Wisdom Saving Throw: DC 13, each creature in a 60-foot Emanation originating from the cloaker. Failure: The target has the Frightened condition until the end of the cloaker’s next turn. Success: The target is immune to this cloaker’s Moan for the next 24 hours.
**Phantasms (Recharge after a Short or Long Rest).** The cloaker casts the Mirror Image spell, requiring no spell components and using Wisdom as the spellcasting ability. The spell ends early if the cloaker starts or ends its turn in Bright Light.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 13, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 7, mod: -2, save: -2}
ac: 14
initiative: 5
hp: 91
max_hp: 91
hp_dice: 14d10+14
speed: 10 ft., Fly 40 ft.
skills: Stealth +5
immunities: Frightened
senses: Darkvision 120 ft.; Passive Perception 12
languages: Deep Speech, Undercommon
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Attach
  kind: melee
  bonus: 6
  damage:
  - {dice: 3d6+3, type: piercing}
  reach: 5
- name: Tail
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+3, type: slashing}
  reach: 10
save_actions:
- name: Moan
  ability: wis
  dc: 13
  damage: []
  half_on_save: false
kind: Large Aberration, Chaotic Neutral
```
