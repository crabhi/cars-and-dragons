---
title: Swarm of Insects
type: monster
summary: 'Medium Swarm of Tiny Beasts, Unaligned. CR 1/2, AC 11, HP 19. Attacks: Bites +3.'
---
### Traits
**Spider Climb.** If the swarm has a Climb Speed, the swarm can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Swarm.** The swarm can occupy another creature’s space and vice versa, and the swarm can move through any opening large enough for a Tiny insect. The swarm can’t regain Hit Points or gain Temporary Hit Points.

### Actions
**Bites.** Melee Attack Roll: +3, reach 5 ft. Hit: 6 (2d4 + 1) Poison damage, or 3 (1d4 + 1) Poison damage if the swarm is Bloodied.

```yaml stats
abilities:
  str: {score: 3, mod: -4, save: -4}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 7, mod: -2, save: -2}
  cha: {score: 1, mod: -5, save: -5}
ac: 11
initiative: 1
hp: 19
max_hp: 19
hp_dice: 3d8+6
speed: 20 ft., Climb or Fly 20 ft. (GM’s choice)
resistances: Bludgeoning, Piercing, Slashing
immunities: Charmed, Frightened, Grappled, Paralyzed, Petrified, Prone, Restrained, Stunned
senses: Blindsight 30 ft.; Passive Perception 8
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Bites
  kind: melee
  bonus: 3
  damage:
  - {dice: 2d4+1, type: poison}
  - {dice: 1d4+1, type: poison, when: if the swarm is Bloodied}
  reach: 5
kind: Medium Swarm of Tiny Beasts, Unaligned
```
