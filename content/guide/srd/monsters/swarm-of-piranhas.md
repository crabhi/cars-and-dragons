---
title: Swarm of Piranhas
type: monster
summary: 'Medium Swarm of Tiny Beasts, Unaligned. CR 1, AC 13, HP 28. Attacks: Bites +5.'
---
### Traits
**Swarm.** The swarm can occupy another creature’s space and vice versa, and the swarm can move through any opening large enough for a Tiny piranha. The swarm can’t regain Hit Points or gain Temporary Hit Points.
**Water Breathing.** The swarm can breathe only underwater.

### Actions
**Bites.** Melee Attack Roll: +5 (with Advantage if the target doesn’t have all its Hit Points), reach 5 ft. Hit: 8 (2d4 + 3) Piercing damage, or 5 (1d4 + 3) Piercing damage if the swarm is Bloodied.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 9, mod: -1, save: -1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 2, mod: -4, save: -4}
ac: 13
initiative: 3
hp: 28
max_hp: 28
hp_dice: 8d8-8
speed: 5 ft., Swim 40 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Charmed, Frightened, Grappled, Paralyzed, Petrified, Prone, Restrained, Stunned
senses: Darkvision 60 ft.; Passive Perception 8
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bites
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d4+3, type: piercing}
  - {dice: 1d4+3, type: piercing, when: if the swarm is Bloodied}
  reach: 5
kind: Medium Swarm of Tiny Beasts, Unaligned
```
