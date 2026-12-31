---
title: Sahuagin Warrior
type: monster
summary: 'Medium Fiend, Lawful Evil. CR 1/2, AC 12, HP 22. Attacks: Claw +3.'
---
### Traits
**Blood Frenzy.** The sahuagin has Advantage on attack rolls against any creature that doesn’t have all its Hit Points.
**Limited Amphibiousness.** The sahuagin can breathe air and water, but it must be submerged at least once every 4 hours to avoid suffocating outside water.
**Shark Telepathy.** The sahuagin can magically control sharks within 120 feet of itself, using a special telepathy.

### Actions
**Multiattack.** The sahuagin makes two Claw attacks.
**Claw.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Slashing damage.

### Bonus Actions
**Aquatic Charge.** The sahuagin swims up to its Swim Speed straight toward an enemy it can see.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 9, mod: -1, save: -1}
ac: 12
initiative: 0
hp: 22
max_hp: 22
hp_dice: 4d8+4
speed: 30 ft., Swim 40 ft.
skills: Perception +5
resistances: Acid, Cold
senses: Darkvision 120 ft.; Passive Perception 15
languages: Sahuagin
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+1, type: slashing}
  reach: 5
kind: Medium Fiend, Lawful Evil
```
