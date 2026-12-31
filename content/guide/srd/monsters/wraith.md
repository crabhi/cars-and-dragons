---
title: Wraith
type: monster
summary: 'Medium or Small Undead, Neutral Evil. CR 5, AC 13, HP 67. Attacks: Life Drain +6.'
---
### Traits
**Incorporeal Movement.** The wraith can move through other creatures and objects as if they were Difficult Terrain. It takes 5 (1d10) Force damage if it ends its turn inside an object.
**Sunlight Sensitivity.** While in sunlight, the wraith has Disadvantage on ability checks and attack rolls.

### Actions
**Life Drain.** Melee Attack Roll: +6, reach 5 ft. Hit: 21 (4d8 + 3) Necrotic damage. If the target is a creature, its Hit Point maximum decreases by an amount equal to the damage taken.
**Create Specter.** The wraith targets a Humanoid corpse within 10 feet of itself that has been dead for no longer than 1 minute. The target’s spirit rises as a Specter in the space of its corpse or in the nearest unoccupied space. The specter is under the wraith’s control. The wraith can have no more than seven specters under its control at a time.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 15, mod: 2, save: 2}
ac: 13
initiative: 3
hp: 67
max_hp: 67
hp_dice: 9d8+27
speed: 5 ft., Fly 60 ft. (hover)
resistances: Acid, Bludgeoning, Cold, Fire, Piercing, Slashing
immunities: Necrotic, Poison; Charmed, Exhaustion, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 60 ft.; Passive Perception 12
languages: Common plus two other languages
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Life Drain
  kind: melee
  bonus: 6
  damage:
  - {dice: 4d8+3, type: necrotic}
  reach: 5
kind: Medium or Small Undead, Neutral Evil
```
