---
title: Dragon Turtle
type: monster
summary: 'Gargantuan Dragon, Neutral. CR 17, AC 20, HP 356. Attacks: Bite +13, Tail +13.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes three Bite attacks. It can replace one attack with a Tail attack.
**Bite.** Melee Attack Roll: +13, reach 15 ft. Hit: 23 (3d10 + 7) Piercing damage plus 7 (2d6) Fire damage. Being underwater doesn’t grant Resistance to this Fire damage.
**Tail.** Melee Attack Roll: +13, reach 15 ft. Hit: 18 (2d10 + 7) Bludgeoning damage. If the target is a Huge or smaller creature, it has the Prone condition.
**Steam Breath (Recharge 5–6).** Constitution Saving Throw: DC 19, each creature in a 60-foot Cone. Failure: 56 (16d6) Fire damage. Success: Half damage. Failure or Success: Being underwater doesn’t grant Resistance to this Fire damage.

```yaml stats
abilities:
  str: {score: 25, mod: 7, save: 7}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 20, mod: 5, save: 11}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 7}
  cha: {score: 12, mod: 1, save: 1}
ac: 20
initiative: 6
hp: 356
max_hp: 356
hp_dice: 23d20+115
speed: 20 ft., Swim 50 ft.
resistances: Fire
senses: Darkvision 120 ft.; Passive Perception 11
languages: Draconic, Primordial (Aquan)
cr: 17
xp: 18000
proficiency: 6
attacks:
- name: Bite
  kind: melee
  bonus: 13
  damage:
  - {dice: 3d10+7, type: piercing}
  - {dice: 2d6, type: fire}
  reach: 15
- name: Tail
  kind: melee
  bonus: 13
  damage:
  - {dice: 2d10+7, type: bludgeoning}
  reach: 15
save_actions:
- name: Steam Breath (Recharge 5–6)
  ability: con
  dc: 19
  damage:
  - {dice: 16d6, type: fire}
  half_on_save: true
kind: Gargantuan Dragon, Neutral
```
