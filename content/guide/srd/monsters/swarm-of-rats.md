---
title: Swarm of Rats
type: monster
summary: 'Medium Swarm of Tiny Beasts, Unaligned. CR 1/4, AC 10, HP 14. Attacks: Bites +2.'
---
### Traits
**Swarm.** The swarm can occupy another creature’s space and vice versa, and the swarm can move through any opening large enough for a Tiny rat. The swarm can’t regain Hit Points or gain Temporary Hit Points.

### Actions
**Bites.** Melee Attack Roll: +2, reach 5 ft. Hit: 5 (2d4) Piercing damage, or 2 (1d4) Piercing damage if the swarm is Bloodied.

```yaml stats
abilities:
  str: {score: 9, mod: -1, save: -1}
  dex: {score: 11, mod: 0, save: 2}
  con: {score: 9, mod: -1, save: -1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 10
initiative: 0
hp: 14
max_hp: 14
hp_dice: 4d8-4
speed: 30 ft., Climb 30 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Charmed, Frightened, Grappled, Paralyzed, Petrified, Prone, Restrained, Stunned
senses: Darkvision 30 ft.; Passive Perception 10
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bites
  kind: melee
  bonus: 2
  damage:
  - {dice: 2d4, type: piercing}
  - {dice: 1d4, type: piercing, when: if the swarm is Bloodied}
  reach: 5
kind: Medium Swarm of Tiny Beasts, Unaligned
```
