---
title: Centaur Trooper
type: monster
summary: 'Large Fey, Neutral Good. CR 2, AC 16, HP 45. Attacks: Pike +6, Longbow +4.'
---
### Actions
**Multiattack.** The centaur makes two attacks, using Pike or Longbow in any combination.
**Pike.** Melee Attack Roll: +6, reach 10 ft. Hit: 9 (1d10 + 4) Piercing damage.
**Longbow.** Ranged Attack Roll: +4, range 150/600 ft. Hit: 6 (1d8 + 2) Piercing damage.

### Bonus Actions
**Trampling Charge (Recharge 5–6).** The centaur moves up to its Speed without provoking Opportunity Attacks and can move through the spaces of Medium or smaller creatures. Each creature whose space the centaur enters is targeted once by the following effect. Strength Saving Throw: DC 14. Failure: 7 (1d6 + 4) Bludgeoning damage, and the target has the Prone condition.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 9, mod: -1, save: -1}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 11, mod: 0, save: 0}
ac: 16
initiative: 2
hp: 45
max_hp: 45
hp_dice: 6d10+12
speed: 50 ft.
skills: Athletics +6, Perception +3
gear: Breastplate, Longbow, Pike
senses: Passive Perception 13
languages: Elvish, Sylvan
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Pike
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+4, type: piercing}
  reach: 10
- name: Longbow
  kind: ranged
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  range: [150, 600]
kind: Large Fey, Neutral Good
```
