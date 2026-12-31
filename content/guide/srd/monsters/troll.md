---
title: Troll
type: monster
summary: 'Large Giant, Chaotic Evil. CR 5, AC 15, HP 94. Attacks: Rend +7.'
---
### Traits
**Loathsome Limbs (4/Day).** If the troll ends any turn Bloodied and took 15+ Slashing damage during that turn, one of the troll’s limbs is severed, falls into the troll’s space, and becomes a Troll Limb. The limb acts immediately after the troll’s turn. The troll has 1 Exhaustion level for each missing limb, and it grows replacement limbs the next time it regains Hit Points.
**Regeneration.** The troll regains 15 Hit Points at the start of each of its turns. If the troll takes Acid or Fire damage, this trait doesn’t function on the troll’s next turn. The troll dies only if it starts its turn with 0 Hit Points and doesn’t regenerate.

### Actions
**Multiattack.** The troll makes three Rend attacks.
**Rend.** Melee Attack Roll: +7, reach 10 ft. Hit: 11 (2d6 + 4) Slashing damage.

### Bonus Actions
**Charge.** The troll moves up to half its Speed straight toward an enemy it can see.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 20, mod: 5, save: 5}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 9, mod: -1, save: -1}
  cha: {score: 7, mod: -2, save: -2}
ac: 15
initiative: 1
hp: 94
max_hp: 94
hp_dice: 9d10+45
speed: 30 ft.
skills: Perception +5
senses: Darkvision 60 ft.; Passive Perception 15
languages: Giant
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: slashing}
  reach: 10
kind: Large Giant, Chaotic Evil
```
