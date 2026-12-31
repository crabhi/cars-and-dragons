---
title: Bearded Devil
type: monster
summary: 'Medium Fiend (Devil), Lawful Evil. CR 3, AC 13, HP 58. Attacks: Beard +5, Infernal Glaive +5.'
---
### Traits
**Magic Resistance.** The devil has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The devil makes one Beard attack and one Infernal Glaive attack.
**Beard.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Piercing damage, and the target has the Poisoned condition until the start of the devil’s next turn. Until this poison ends, the target can’t regain Hit Points.
**Infernal Glaive.** Melee Attack Roll: +5, reach 10 ft. Hit: 8 (1d10 + 3) Slashing damage. If the target is a creature and doesn’t already have an infernal wound, it is subjected to the following effect. Constitution Saving Throw: DC 12. Failure: The target receives an infernal wound. While wounded, the target loses 5 (1d10) Hit Points at the start of each of its turns. The wound closes after 1 minute, after a spell restores Hit Points to the target, or after the target or a creature within 5 feet of it takes an action to stanch the wound, doing so by succeeding on a DC 12 Wisdom (Medicine) check.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 5}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 15, mod: 2, save: 4}
  int: {score: 9, mod: -1, save: -1}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 14, mod: 2, save: 4}
ac: 13
initiative: 2
hp: 58
max_hp: 58
hp_dice: 9d8+18
speed: 30 ft.
resistances: Cold
immunities: Fire, Poison; Frightened, Poisoned
senses: Darkvision 120 ft. (unimpeded by magical Darkness); Passive Perception 10
languages: Infernal; telepathy 120 ft.
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Beard
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: piercing}
  reach: 5
- name: Infernal Glaive
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d10+3, type: slashing}
  reach: 10
kind: Medium Fiend (Devil), Lawful Evil
```
