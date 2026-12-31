---
title: Ghoul
type: monster
summary: 'Medium Undead, Chaotic Evil. CR 1, AC 12, HP 22. Attacks: Bite +4, Claw +4.'
---
### Actions
**Multiattack.** The ghoul makes two Bite attacks.
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage plus 3 (1d6) Necrotic damage.
**Claw.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Slashing damage. If the target is a creature that isn’t an Undead or elf, it is subjected to the following effect. Constitution Saving Throw: DC 10. Failure: The target has the Paralyzed condition until the end of its next turn.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 6, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 22
max_hp: 22
hp_dice: 5d8
speed: 30 ft.
immunities: Poison; Charmed, Exhaustion, Poisoned
senses: Darkvision 60 ft.; Passive Perception 10
languages: Common
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 1d6, type: necrotic}
  reach: 5
- name: Claw
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: slashing}
  reach: 5
kind: Medium Undead, Chaotic Evil
```
