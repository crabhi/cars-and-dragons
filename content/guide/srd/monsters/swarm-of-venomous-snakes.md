---
title: Swarm of Venomous Snakes
type: monster
summary: 'Medium Swarm of Tiny Beasts, Unaligned. CR 2, AC 14, HP 36. Attacks: Bites +6.'
---
### Traits
**Swarm.** The swarm can occupy another creature’s space and vice versa, and the swarm can move through any opening large enough for a Tiny snake. The swarm can’t regain Hit Points or gain Temporary Hit Points.

### Actions
**Bites.** Melee Attack Roll: +6, reach 5 ft. Hit: 8 (1d8 + 4) Piercing damage—or 6 (1d4 + 4) Piercing damage if the swarm is Bloodied—plus 10 (3d6) Poison damage.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 18, mod: 4, save: 4}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 14
initiative: 4
hp: 36
max_hp: 36
hp_dice: 8d8
speed: 30 ft., Swim 30 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Charmed, Frightened, Grappled, Paralyzed, Petrified, Prone, Restrained, Stunned
senses: Blindsight 10 ft.; Passive Perception 10
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bites
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d8+4, type: piercing}
  - {dice: 1d4+4, type: piercing, when: if the swarm is Bloodied—plus 10 (3d6) Poison damage}
  - {dice: 3d6, type: poison}
  reach: 5
kind: Medium Swarm of Tiny Beasts, Unaligned
```
