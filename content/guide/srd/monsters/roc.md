---
title: Roc
type: monster
summary: 'Gargantuan Monstrosity, Unaligned. CR 11, AC 15, HP 248. Attacks: Beak +13, Talons +13.'
---
### Actions
**Multiattack.** The roc makes two Beak attacks. It can replace one attack with a Talons attack.
**Beak.** Melee Attack Roll: +13, reach 10 ft. Hit: 28 (3d12 + 9) Piercing damage.
**Talons.** Melee Attack Roll: +13, reach 5 ft. Hit: 23 (4d6 + 9) Slashing damage. If the target is a Huge or smaller creature, it has the Grappled condition (escape DC 19) from both talons, and it has the Restrained condition until the grapple ends.

### Bonus Actions
**Swoop (Recharge 5–6).** If the roc has a creature Grappled, the roc flies up to half its Fly Speed without provoking Opportunity Attacks and drops that creature.

```yaml stats
abilities:
  str: {score: 28, mod: 9, save: 9}
  dex: {score: 10, mod: 0, save: 4}
  con: {score: 20, mod: 5, save: 5}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 4}
  cha: {score: 9, mod: -1, save: -1}
ac: 15
initiative: 8
hp: 248
max_hp: 248
hp_dice: 16d20+80
speed: 20 ft., Fly 120 ft.
skills: Perception +8
senses: Passive Perception 18
languages: None
cr: 11
xp: 7200
proficiency: 4
attacks:
- name: Beak
  kind: melee
  bonus: 13
  damage:
  - {dice: 3d12+9, type: piercing}
  reach: 10
- name: Talons
  kind: melee
  bonus: 13
  damage:
  - {dice: 4d6+9, type: slashing}
  reach: 5
kind: Gargantuan Monstrosity, Unaligned
```
