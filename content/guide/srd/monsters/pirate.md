---
title: Pirate
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1, AC 14, HP 33. Attacks: Dagger +5.'
---
### Actions
**Multiattack.** The pirate makes two Dagger attacks. It can replace one attack with a use of Enthralling Panache.
**Dagger.** Melee or Ranged Attack Roll: +5, reach 5 ft. or range 20/60 ft. Hit: 5 (1d4 + 3) Piercing damage.
**Enthralling Panache.** Wisdom Saving Throw: DC 12, one creature the pirate can see within 30 feet. Failure:
The target has the Charmed condition until the start of the pirate’s next turn.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 16, mod: 3, save: 5}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 14, mod: 2, save: 4}
ac: 14
initiative: 5
hp: 33
max_hp: 33
hp_dice: 6d8+6
speed: 30 ft.
gear: Daggers (6), Leather Armor
senses: Passive Perception 11
languages: Common plus one other language
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Dagger
  kind: melee or ranged
  bonus: 5
  damage:
  - {dice: 1d4+3, type: piercing}
  reach: 5
  range: [20, 60]
save_actions:
- name: Enthralling Panache
  ability: wis
  dc: 12
  damage: []
  half_on_save: false
kind: Medium or Small Humanoid, Neutral
```
