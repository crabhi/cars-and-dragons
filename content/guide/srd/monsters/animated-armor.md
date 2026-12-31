---
title: Animated Armor
type: monster
summary: 'Medium Construct, Unaligned. CR 1, AC 18, HP 33. Attacks: Slam +4.'
---
### Actions
**Multiattack.** The armor makes two Slam attacks.
**Slam.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Bludgeoning damage.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 3, mod: -4, save: -4}
  cha: {score: 1, mod: -5, save: -5}
ac: 18
initiative: 2
hp: 33
max_hp: 33
hp_dice: 6d8+6
speed: 25 ft.
immunities: Poison, Psychic; Charmed, Deafened, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Blindsight 60 ft.; Passive Perception 6
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Slam
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: bludgeoning}
  reach: 5
kind: Medium Construct, Unaligned
```
