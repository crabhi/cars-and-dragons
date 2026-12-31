---
title: Winter Wolf
type: monster
summary: 'Large Monstrosity, Neutral Evil. CR 3, AC 13, HP 75. Attacks: Bite +6.'
---
### Traits
**Pack Tactics.** The wolf has Advantage on an attack roll against a creature if at least one of the wolf’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Bite.** Melee Attack Roll: +6, reach 5 ft. Hit: 11 (2d6 + 4) Piercing damage. If the target is a Large or smaller creature, it has the Prone condition.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 12, each creature in a 15-foot Cone. Failure: 18 (4d8) Cold damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 1
hp: 75
max_hp: 75
hp_dice: 10d10+20
speed: 50 ft.
skills: Perception +5, Stealth +5
immunities: Cold
senses: Passive Perception 15
languages: Common, Giant
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+4, type: piercing}
  reach: 5
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 12
  damage:
  - {dice: 4d8, type: cold}
  half_on_save: true
kind: Large Monstrosity, Neutral Evil
```
