---
title: Ochre Jelly
type: monster
summary: 'Large Ooze, Unaligned. CR 2, AC 8, HP 52. Attacks: Pseudopod +4.'
---
### Traits
**Amorphous.** The jelly can move through a space as narrow as 1 inch without expending extra movement to do so.
**Spider Climb.** The jelly can climb difficult surfaces, including along ceilings, without needing to make an ability check.

### Actions
**Pseudopod.** Melee Attack Roll: +4, reach 5 ft. Hit: 12 (3d6 + 2) Acid damage.

### Reactions
**Split.** Trigger: While the jelly is Large or Medium and has 10+ Hit Points, it becomes Bloodied or is subjected to Lightning or Slashing damage. Response: The jelly splits into two new Ochre Jellies. Each new jelly is one size smaller than the original jelly and acts on its Initiative. The original jelly’s Hit Points are divided evenly between the new jellies (round down).

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 6, mod: -2, save: -2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 6, mod: -2, save: -2}
  cha: {score: 1, mod: -5, save: -5}
ac: 8
initiative: -2
hp: 52
max_hp: 52
hp_dice: 7d10+14
speed: 20 ft., Climb 20 ft.
resistances: Acid
immunities: Lightning, Slashing; Charmed, Deafened, Exhaustion, Frightened, Grappled, Prone, Restrained
senses: Blindsight 60 ft.; Passive Perception 8
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Pseudopod
  kind: melee
  bonus: 4
  damage:
  - {dice: 3d6+2, type: acid}
  reach: 5
kind: Large Ooze, Unaligned
```
