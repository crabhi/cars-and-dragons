---
title: Giant Spider
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 14, HP 26. Attacks: Bite +5.'
---
### Traits
**Spider Climb.** The spider can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Web Walker.** The spider ignores movement restrictions caused by webs, and it knows the location of any other creature in contact with the same web.

### Actions
**Bite.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage plus 7 (2d6) Poison damage.
**Web (Recharge 5–6).** Dexterity Saving Throw: DC 13, one creature the spider can see within 60 feet. Failure: The target has the Restrained condition until the web is destroyed (AC 10; HP 5; Vulnerability to Fire damage; Immunity to Poison and Psychic damage).

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 4, mod: -3, save: -3}
ac: 14
initiative: 3
hp: 26
max_hp: 26
hp_dice: 4d10+4
speed: 30 ft., Climb 30 ft.
skills: Perception +4, Stealth +7
senses: Darkvision 60 ft.; Passive Perception 14
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  - {dice: 2d6, type: poison}
  reach: 5
save_actions:
- name: Web (Recharge 5–6)
  ability: dex
  dc: 13
  damage: []
  half_on_save: false
kind: Large Beast, Unaligned
```
