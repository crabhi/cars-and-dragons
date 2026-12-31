---
title: Otyugh
type: monster
summary: 'Large Aberration, Neutral. CR 5, AC 14, HP 104. Attacks: Bite +6, Tentacle +6.'
---
### Actions
**Multiattack.** The otyugh makes one Bite attack and two Tentacle attacks.
**Bite.** Melee Attack Roll: +6, reach 5 ft. Hit: 12 (2d8 + 3) Piercing damage, and the target has the Poisoned condition. Whenever the Poisoned target finishes a Long Rest, it is subjected to the following effect. Constitution Saving Throw: DC 15. Failure: The target’s Hit Point maximum decreases by 5 (1d10) and doesn’t return to normal until the Poisoned condition ends on the target. Success: The Poisoned condition ends.
**Tentacle.** Melee Attack Roll: +6, reach 10 ft. Hit: 12 (2d8 + 3) Piercing damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 13) from one of two tentacles.
**Tentacle Slam.** Constitution Saving Throw: DC 14, each creature Grappled by the otyugh. Failure: 16 (3d8 + 3) Bludgeoning damage, and the target has the Stunned condition until the start of the otyugh’s next turn. Success: Half damage only.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 19, mod: 4, save: 7}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 14
initiative: 0
hp: 104
max_hp: 104
hp_dice: 11d10+44
speed: 30 ft.
senses: Darkvision 120 ft.; Passive Perception 11
languages: Otyugh; telepathy 120 ft. (doesn’t allow the receiving creature to respond telepathically)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d8+3, type: piercing}
  reach: 5
- name: Tentacle
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d8+3, type: piercing}
  reach: 10
save_actions:
- name: Tentacle Slam
  ability: con
  dc: 14
  damage:
  - {dice: 3d8+3, type: bludgeoning}
  half_on_save: true
kind: Large Aberration, Neutral
```
