---
title: Animated Rug of Smothering
type: monster
summary: 'Large Construct, Unaligned. CR 2, AC 12, HP 27. Attacks: Smother +5.'
---
### Actions
**Smother.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Bludgeoning damage. If the target is a Medium or smaller creature, the rug can give it the Grappled condition (escape DC 13) instead of dealing damage. Until the grapple ends, the target has the Blinded and Restrained conditions, is suffocating, and takes 10 (2d6 + 3) Bludgeoning damage at the start of each of its turns. The rug can smother only one creature at a time. While grappling the target, the rug can’t take this action, the rug halves the damage it takes (round down), and the target takes the same amount of damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 3, mod: -4, save: -4}
  cha: {score: 1, mod: -5, save: -5}
ac: 12
initiative: 4
hp: 27
max_hp: 27
hp_dice: 5d10
speed: 10 ft.
immunities: Poison, Psychic; Charmed, Deafened, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Blindsight 60 ft.; Passive Perception 6
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Smother
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: bludgeoning}
  - {dice: 2d6+3, type: bludgeoning}
  reach: 5
kind: Large Construct, Unaligned
```
