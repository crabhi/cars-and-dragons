---
title: Dretch
type: monster
summary: 'Small Fiend (Demon), Chaotic Evil. CR 1/4, AC 11, HP 18. Attacks: Rend +3.'
---
### Actions
**Rend.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Slashing damage.
**Fetid Cloud (1/Day).** Constitution Saving Throw: DC 11, each creature in a 10-foot Emanation originating from the dretch. Failure: The target has the Poisoned condition until the end of its next turn. While Poisoned, the creature can take either an action or a Bonus Action on its turn, not both, and it can’t take Reactions.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 11, mod: 0, save: 0}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 3, mod: -4, save: -4}
ac: 11
initiative: 0
hp: 18
max_hp: 18
hp_dice: 4d6+4
speed: 20 ft.
resistances: Cold, Fire, Lightning
immunities: Poison; Poisoned
senses: Darkvision 60 ft.; Passive Perception 9
languages: Abyssal; telepathy 60 ft. (works only with creatures that understand Abyssal)
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+1, type: slashing}
  reach: 5
save_actions:
- name: Fetid Cloud (1/Day)
  ability: con
  dc: 11
  damage: []
  half_on_save: false
kind: Small Fiend (Demon), Chaotic Evil
```
