---
title: Horned Devil
type: monster
summary: 'Large Fiend (Devil), Lawful Evil. CR 11, AC 18, HP 199. Attacks: Searing Fork +10, Hurl Flame +8.'
---
### Traits
**Diabolical Restoration.** If the devil dies outside the Nine Hells, its body disappears in sulfurous smoke, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.
**Magic Resistance.** The devil has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The devil makes three attacks, using Searing Fork or Hurl Flame in any combination. It can replace one attack with a use of Infernal Tail.
**Searing Fork.** Melee Attack Roll: +10, reach 10 ft. Hit: 15 (2d8 + 6) Piercing damage plus 9 (2d8) Fire damage.
**Hurl Flame.** Ranged Attack Roll: +8, range 150 ft. Hit: 26 (5d8 + 4) Fire damage. If the target is a flammable object that isn’t being worn or carried, it starts burning.
**Infernal Tail.** Dexterity Saving Throw: DC 17, one creature the devil can see within 10 feet. Failure: 10 (1d8 + 6) Necrotic damage, and the target receives an infernal wound if it doesn’t have one. While wounded, the target loses 10 (3d6) Hit Points at the start of each of its turns. The wound closes after 1 minute, after a spell restores Hit Points to the target, or after the target or a creature within 5 feet of it takes an action to stanch the wound, doing so by succeeding on a DC 17 Wisdom (Medicine) check.

```yaml stats
abilities:
  str: {score: 22, mod: 6, save: 10}
  dex: {score: 17, mod: 3, save: 7}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 7}
  cha: {score: 18, mod: 4, save: 8}
ac: 18
initiative: 7
hp: 199
max_hp: 199
hp_dice: 19d10+95
speed: 30 ft., Fly 60 ft.
resistances: Cold
immunities: Fire, Poison; Poisoned
senses: Darkvision 150 ft. (unimpeded by magical Darkness); Passive Perception 13
languages: Infernal; telepathy 120 ft.
cr: 11
xp: 7200
proficiency: 4
attacks:
- name: Searing Fork
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d8+6, type: piercing}
  - {dice: 2d8, type: fire}
  reach: 10
- name: Hurl Flame
  kind: ranged
  bonus: 8
  damage:
  - {dice: 5d8+4, type: fire}
  range: [150, 150]
save_actions:
- name: Infernal Tail
  ability: dex
  dc: 17
  damage:
  - {dice: 1d8+6, type: necrotic}
  half_on_save: false
kind: Large Fiend (Devil), Lawful Evil
```
