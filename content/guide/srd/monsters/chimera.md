---
title: Chimera
type: monster
summary: 'Large Monstrosity, Chaotic Evil. CR 6, AC 14, HP 114. Attacks: Bite +7, Claw +7, Ram +7.'
---
### Actions
**Multiattack.** The chimera makes one Ram attack, one Bite attack, and one Claw attack. It can replace the Claw attack with a use of Fire Breath if available.
**Bite.** Melee Attack Roll: +7, reach 5 ft. Hit: 11 (2d6 + 4) Piercing damage, or 18 (4d6 + 4) Piercing damage if the chimera had Advantage on the attack roll.
**Claw.** Melee Attack Roll: +7, reach 5 ft. Hit: 7 (1d6 + 4) Slashing damage.
**Ram.** Melee Attack Roll: +7, reach 5 ft. Hit: 10 (1d12 + 4) Bludgeoning damage. If the target is a Medium or smaller creature, it has the Prone condition.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 15, each creature in a 15-foot Cone. Failure: 31 (7d8) Fire damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 19, mod: 4, save: 4}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 10, mod: 0, save: 0}
ac: 14
initiative: 0
hp: 114
max_hp: 114
hp_dice: 12d10+48
speed: 30 ft., Fly 60 ft.
skills: Perception +8
senses: Darkvision 60 ft.; Passive Perception 18
languages: Understands Draconic but can’t speak
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: piercing}
  - {dice: 4d6+4, type: piercing, when: if the chimera had Advantage on the attack roll}
  reach: 5
- name: Claw
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d6+4, type: slashing}
  reach: 5
- name: Ram
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d12+4, type: bludgeoning}
  reach: 5
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 15
  damage:
  - {dice: 7d8, type: fire}
  half_on_save: true
kind: Large Monstrosity, Chaotic Evil
```
