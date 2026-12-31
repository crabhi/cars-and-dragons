---
title: Swarm of Crawling Claws
type: monster
summary: 'Medium Swarm of Tiny Undead, Neutral Evil. CR 3, AC 12, HP 49. Attacks: Swarm of Grasping Hands +4.'
---
### Traits
**Swarm.** The swarm can occupy another creature’s space and vice versa, and the swarm can move through any opening large enough for a Tiny creature. The swarm can’t regain Hit Points or gain Temporary Hit Points.

### Actions
**Swarm of Grasping Hands.** Melee Attack Roll: +4, reach 5 ft. Hit: 20 (4d8 + 2) Necrotic damage, or 11 (2d8 + 2) Necrotic damage if the swarm is Bloodied. If the target is a Medium or smaller creature, it has the Prone condition.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 12
initiative: 2
hp: 49
max_hp: 49
hp_dice: 11d8
speed: 30 ft., Climb 30 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Necrotic, Poison; Charmed, Exhaustion, Frightened, Grappled, Incapacitated, Paralyzed, Petrified, Poisoned, Prone, Restrained, Stunned
senses: Blindsight 30 ft.; Passive Perception 10
languages: Understands Common but can’t speak
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Swarm of Grasping Hands
  kind: melee
  bonus: 4
  damage:
  - {dice: 4d8+2, type: necrotic}
  - {dice: 2d8+2, type: necrotic, when: if the swarm is Bloodied}
  reach: 5
kind: Medium Swarm of Tiny Undead, Neutral Evil
```
