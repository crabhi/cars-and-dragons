---
title: Giant Elk
type: monster
summary: 'Huge Celestial, Neutral Good. CR 2, AC 14, HP 42. Attacks: Ram +6.'
---
### Actions
**Ram.** Melee Attack Roll: +6, reach 10 ft. Hit: 11 (2d6 + 4) Bludgeoning damage plus 5 (2d4) Radiant damage. If the target is a Huge or smaller creature and the elk moved 20+ feet straight toward it immediately before the hit, the target takes an extra 5 (2d4) Bludgeoning damage and has the Prone condition.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 6}
  dex: {score: 18, mod: 4, save: 6}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 10, mod: 0, save: 0}
ac: 14
initiative: 6
hp: 42
max_hp: 42
hp_dice: 5d12+10
speed: 60 ft.
skills: Perception +4
resistances: Necrotic, Radiant
senses: Darkvision 90 ft.; Passive Perception 14
languages: Celestial; understands Common, Elvish, and Sylvan but can’t speak them
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Ram
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+4, type: bludgeoning}
  - {dice: 2d4, type: radiant}
  - {dice: 2d4, type: bludgeoning}
  reach: 10
kind: Huge Celestial, Neutral Good
```
