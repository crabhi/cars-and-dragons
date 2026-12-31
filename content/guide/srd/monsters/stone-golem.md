---
title: Stone Golem
type: monster
summary: 'Large Construct, Unaligned. CR 10, AC 18, HP 220. Attacks: Slam +10, Force Bolt +9.'
---
### Traits
**Immutable Form.** The golem can’t shape-shift.
**Magic Resistance.** The golem has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The golem makes two attacks, using Slam or Force Bolt in any combination.
**Slam.** Melee Attack Roll: +10, reach 5 ft. Hit: 15 (2d8 + 6) Bludgeoning damage plus 9 (2d8) Force damage.
**Force Bolt.** Ranged Attack Roll: +9, range 120 ft. Hit: 22 (4d10) Force damage.

### Bonus Actions
**Slow (Recharge 5–6).** The golem casts the Slow spell, requiring no spell components and using Constitution as the spellcasting ability (spell save DC 17).

```yaml stats
abilities:
  str: {score: 22, mod: 6, save: 6}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 20, mod: 5, save: 5}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 1, mod: -5, save: -5}
ac: 18
initiative: 3
hp: 220
max_hp: 220
hp_dice: 21d10+105
speed: 30 ft.
immunities: Poison, Psychic; Charmed, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Darkvision 120 ft.; Passive Perception 10
languages: Understands Common plus two other languages but can’t speak
cr: 10
xp: 5900
proficiency: 4
attacks:
- name: Slam
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d8+6, type: bludgeoning}
  - {dice: 2d8, type: force}
  reach: 5
- name: Force Bolt
  kind: ranged
  bonus: 9
  damage:
  - {dice: 4d10, type: force}
  range: [120, 120]
kind: Large Construct, Unaligned
```
