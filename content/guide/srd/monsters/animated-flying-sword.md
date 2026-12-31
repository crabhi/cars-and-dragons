---
title: Animated Flying Sword
type: monster
summary: 'Small Construct, Unaligned. CR 1/4, AC 17, HP 14. Attacks: Slash +4.'
---
### Actions
**Slash.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Slashing damage.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 15, mod: 2, save: 4}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 5, mod: -3, save: -3}
  cha: {score: 1, mod: -5, save: -5}
ac: 17
initiative: 4
hp: 14
max_hp: 14
hp_dice: 4d6
speed: 5 ft., Fly 50 ft. (hover)
immunities: Poison, Psychic; Charmed, Deafened, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Blindsight 60 ft.; Passive Perception 7
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Slash
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: slashing}
  reach: 5
kind: Small Construct, Unaligned
```
