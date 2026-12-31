---
title: Violet Fungus
type: monster
summary: 'Medium Plant, Unaligned. CR 1/4, AC 5, HP 18. Attacks: Rotting Touch +2.'
---
### Actions
**Multiattack.** The fungus makes two Rotting Touch attacks.
**Rotting Touch.** Melee Attack Roll: +2, reach 10 ft. Hit: 4 (1d8) Necrotic damage.

```yaml stats
abilities:
  str: {score: 3, mod: -4, save: -4}
  dex: {score: 1, mod: -5, save: -5}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 3, mod: -4, save: -4}
  cha: {score: 1, mod: -5, save: -5}
ac: 5
initiative: -5
hp: 18
max_hp: 18
hp_dice: 4d8
speed: 5 ft.
immunities: Blinded, Charmed, Deafened, Frightened
senses: Blindsight 30 ft.; Passive Perception 6
languages: None
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Rotting Touch
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d8, type: necrotic}
  reach: 10
kind: Medium Plant, Unaligned
```
