---
title: Roper
type: monster
summary: 'Large Aberration, Neutral Evil. CR 5, AC 20, HP 93. Attacks: Bite +7, Tentacle +7.'
---
### Traits
**Spider Climb.** The roper can climb difficult surfaces, including along ceilings, without needing to make an ability check.

### Actions
**Multiattack.** The roper makes two Tentacle attacks, uses Reel, and makes two Bite attacks.
**Bite.** Melee Attack Roll: +7, reach 5 ft. Hit: 17 (3d8 + 4) Piercing damage.
**Tentacle.** Melee Attack Roll: +7, reach 60 ft. Hit: The target has the Grappled condition (escape DC 14) from one of six tentacles, and the target has the Poisoned condition until the grapple ends. The tentacle can be damaged, freeing a creature it has Grappled when destroyed (AC 20, HP 10, Immunity to Poison and Psychic damage). Damaging the tentacle deals no damage to the roper, and a destroyed tentacle regrows at the start of the roper’s next turn.
**Reel.** The roper pulls each creature Grappled by it up to 30 feet straight toward it.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 6, mod: -2, save: -2}
ac: 20
initiative: 5
hp: 93
max_hp: 93
hp_dice: 11d10+33
speed: 10 ft., Climb 20 ft.
skills: Perception +6, Stealth +5
senses: Darkvision 60 ft.; Passive Perception 16
languages: None
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 7
  damage:
  - {dice: 3d8+4, type: piercing}
  reach: 5
- name: Tentacle
  kind: melee
  bonus: 7
  damage: []
  reach: 60
kind: Large Aberration, Neutral Evil
```
