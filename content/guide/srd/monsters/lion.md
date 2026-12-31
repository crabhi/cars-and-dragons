---
title: Lion
type: monster
summary: 'Large Beast, Unaligned. CR 1, AC 12, HP 22. Attacks: Rend +5.'
---
### Traits
**Pack Tactics.** The lion has Advantage on an attack roll against a creature if at least one of the lion’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.
**Running Leap.** With a 10-foot running start, the lion can Long Jump up to 25 feet.

### Actions
**Multiattack.** The lion makes two Rend attacks. It can replace one attack with a use of Roar.
**Rend.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Slashing damage.
**Roar.** Wisdom Saving Throw: DC 11, one creature within 15 feet. Failure: The target has the Frightened condition until the start of the lion’s next turn.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 12
initiative: 2
hp: 22
max_hp: 22
hp_dice: 4d10
speed: 50 ft.
skills: Perception +3, Stealth +4
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: slashing}
  reach: 5
save_actions:
- name: Roar
  ability: wis
  dc: 11
  damage: []
  half_on_save: false
kind: Large Beast, Unaligned
```
