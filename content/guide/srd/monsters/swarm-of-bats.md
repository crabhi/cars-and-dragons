---
title: Swarm of Bats
type: monster
summary: 'Large Swarm of Tiny Beasts, Unaligned. CR 1/4, AC 12, HP 11. Attacks: Bites +4.'
---
### Traits
**Swarm.** The swarm can occupy another creature’s space and vice versa, and the swarm can move through any opening large enough for a Tiny bat. The swarm can’t regain Hit Points or gain Temporary Hit Points.

### Actions
**Bites.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (2d4) Piercing damage, or 2 (1d4) Piercing damage if the swarm is Bloodied.

```yaml stats
abilities:
  str: {score: 5, mod: -3, save: -3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 4, mod: -3, save: -3}
ac: 12
initiative: 2
hp: 11
max_hp: 11
hp_dice: 2d10
speed: 5 ft., Fly 30 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Charmed, Frightened, Grappled, Paralyzed, Petrified, Prone, Restrained, Stunned
senses: Blindsight 60 ft.; Passive Perception 11
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Bites
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d4, type: piercing}
  - {dice: 1d4, type: piercing, when: if the swarm is Bloodied}
  reach: 5
kind: Large Swarm of Tiny Beasts, Unaligned
```
