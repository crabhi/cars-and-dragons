---
title: Swarm of Ravens
type: monster
summary: 'Medium Swarm of Tiny Beasts, Unaligned. CR 1/4, AC 12, HP 11. Attacks: Beaks +4.'
---
### Traits
**Swarm.** The swarm can occupy another creature’s space and vice versa, and the swarm can move through any opening large enough for a Tiny raven. The swarm can’t regain Hit Points or gain Temporary Hit Points.

### Actions
**Beaks.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage, or 2 (1d4) Piercing damage if the swarm is Bloodied.
**Cacophony (Recharge 6).** Wisdom Saving Throw: DC 10, one creature in the swarm’s space. Failure: The target has the Deafened condition until the start of the swarm’s next turn. While Deafened, the target also has Disadvantage on ability checks and attack rolls.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 10 ft., Fly 50 ft.
skills: Perception +5
resistances: Bludgeoning, Piercing, Slashing
immunities: Charmed, Frightened, Grappled, Paralyzed, Petrified, Prone, Restrained, Stunned
senses: Passive Perception 15
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Beaks
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 1d4, type: piercing, when: if the swarm is Bloodied}
  reach: 5
save_actions:
- name: Cacophony (Recharge 6)
  ability: wis
  dc: 10
  damage: []
  half_on_save: false
kind: Medium Swarm of Tiny Beasts, Unaligned
```
