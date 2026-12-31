---
title: Chuul
type: monster
summary: 'Large Aberration, Chaotic Evil. CR 4, AC 16, HP 76. Attacks: Pincer +6.'
---
### Traits
**Amphibious.** The chuul can breathe air and water.
**Sense Magic.** The chuul senses magic within 120 feet of itself. This trait otherwise works like the Detect Magic spell but isn’t itself magical.

### Actions
**Multiattack.** The chuul makes two Pincer attacks and uses Paralyzing Tentacles.
**Pincer.** Melee Attack Roll: +6, reach 10 ft. Hit: 9 (1d10 + 4) Bludgeoning damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 14) from one of two pincers.
**Paralyzing Tentacles.** Constitution Saving Throw: DC 13, one creature Grappled by the chuul. Failure: The target has the Poisoned condition and repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically. While Poisoned, the target has the Paralyzed condition.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 16
initiative: 0
hp: 76
max_hp: 76
hp_dice: 9d10+27
speed: 30 ft., Swim 30 ft.
skills: Perception +4
immunities: Poison; Poisoned
senses: Darkvision 60 ft.; Passive Perception 14
languages: Understands Deep Speech but can’t speak
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Pincer
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+4, type: bludgeoning}
  reach: 10
save_actions:
- name: Paralyzing Tentacles
  ability: con
  dc: 13
  damage: []
  half_on_save: false
kind: Large Aberration, Chaotic Evil
```
