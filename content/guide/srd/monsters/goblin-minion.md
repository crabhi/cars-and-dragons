---
title: Goblin Minion
type: monster
summary: 'Small Fey (Goblinoid), Chaotic Neutral. CR 1/8, AC 12, HP 7. Attacks: Dagger +4.'
---
### Actions
**Dagger.** Melee or Ranged Attack Roll: +4, reach 5 ft. or range 20/60 ft. Hit: 4 (1d4 + 2) Piercing damage.

### Bonus Actions
**Nimble Escape.** The goblin takes the Disengage or Hide action.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 8, mod: -1, save: -1}
ac: 12
initiative: 2
hp: 7
max_hp: 7
hp_dice: 2d6
speed: 30 ft.
skills: Stealth +6
gear: Daggers (3)
senses: Darkvision 60 ft.; Passive Perception 9
languages: Common, Goblin
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Dagger
  kind: melee or ranged
  bonus: 4
  damage:
  - {dice: 1d4+2, type: piercing}
  reach: 5
  range: [20, 60]
kind: Small Fey (Goblinoid), Chaotic Neutral
```
