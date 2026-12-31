---
title: Barbed Devil
type: monster
summary: 'Medium Fiend (Devil), Lawful Evil. CR 5, AC 15, HP 110. Attacks: Claws +6, Tail +6, Hurl Flame +5.'
---
### Traits
**Barbed Hide.** At the start of each of its turns, the devil deals 5 (1d10) Piercing damage to any creature it is grappling or any creature grappling it.
**Diabolical Restoration.** If the devil dies outside the Nine Hells, its body disappears in sulfurous smoke, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.
**Magic Resistance.** The devil has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The devil makes one Claws attack and one Tail attack, or it makes two Hurl Flame attacks.
**Claws.** Melee Attack Roll: +6, reach 5 ft. Hit: 10 (2d6 + 3) Piercing damage. If the target is a Large or smaller
creature, it has the Grappled condition (escape DC 13) from both claws.
**Tail.** Melee Attack Roll: +6, reach 10 ft. Hit: 14 (2d10 + 3) Slashing damage.
**Hurl Flame.** Ranged Attack Roll: +5, range 150 ft. Hit: 17 (5d6) Fire damage. If the target is a flammable object that isn’t being worn or carried, it starts burning.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 6}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 18, mod: 4, save: 7}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 5}
  cha: {score: 14, mod: 2, save: 5}
ac: 15
initiative: 3
hp: 110
max_hp: 110
hp_dice: 13d8+52
speed: 30 ft., Climb 30 ft.
skills: Deception +5, Insight +5, Perception +8
resistances: Cold
immunities: Fire, Poison; Poisoned
senses: Darkvision 120 ft. (unimpeded by magical Darkness); Passive Perception 18
languages: Infernal; telepathy 120 ft.
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Claws
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+3, type: piercing}
  reach: 5
- name: Tail
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d10+3, type: slashing}
  reach: 10
- name: Hurl Flame
  kind: ranged
  bonus: 5
  damage:
  - {dice: 5d6, type: fire}
  range: [150, 150]
kind: Medium Fiend (Devil), Lawful Evil
```
