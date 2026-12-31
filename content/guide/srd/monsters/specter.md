---
title: Specter
type: monster
summary: 'Medium Undead, Chaotic Evil. CR 1, AC 12, HP 22. Attacks: Life Drain +4.'
---
### Traits
**Incorporeal Movement.** The specter can move through other creatures and objects as if they were Difficult Terrain. It takes 5 (1d10) Force damage if it ends its turn inside an object.
**Sunlight Sensitivity.** While in sunlight, the specter has Disadvantage on ability checks and attack rolls.

### Actions
**Life Drain.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (2d6) Necrotic damage. If the target is a creature, its Hit Point maximum decreases by an amount equal to the damage taken.

```yaml stats
abilities:
  str: {score: 1, mod: -5, save: -5}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 11, mod: 0, save: 0}
ac: 12
initiative: 2
hp: 22
max_hp: 22
hp_dice: 5d8
speed: 30 ft., Fly 50 ft. (hover)
resistances: Acid, Bludgeoning, Cold, Fire, Lightning, Piercing, Slashing, Thunder
immunities: Necrotic, Poison; Charmed, Exhaustion, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 60 ft.; Passive Perception 10
languages: Understands Common plus one other language but can’t speak
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Life Drain
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d6, type: necrotic}
  reach: 5
kind: Medium Undead, Chaotic Evil
```
