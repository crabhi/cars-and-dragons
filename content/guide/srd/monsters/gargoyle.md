---
title: Gargoyle
type: monster
summary: 'Medium Elemental, Chaotic Evil. CR 2, AC 15, HP 67. Attacks: Claw +4.'
---
### Traits
**Flyby.** The gargoyle doesn’t provoke an Opportunity Attack when it flies out of an enemy’s reach.

### Actions
**Multiattack.** The gargoyle makes two Claw attacks.
**Claw.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (2d4 + 2) Slashing damage.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 7, mod: -2, save: -2}
ac: 15
initiative: 2
hp: 67
max_hp: 67
hp_dice: 9d8+27
speed: 30 ft., Fly 60 ft.
skills: Stealth +4
immunities: Poison; Exhaustion, Petrified, Poisoned
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Terran)
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d4+2, type: slashing}
  reach: 5
kind: Medium Elemental, Chaotic Evil
```
