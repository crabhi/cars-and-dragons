---
title: Mummy
type: monster
summary: 'Medium or Small Undead, Lawful Evil. CR 3, AC 11, HP 58. Attacks: Rotting Fist +5.'
---
### Actions
**Multiattack.** The mummy makes two Rotting Fist attacks and uses Dreadful Glare.
**Rotting Fist.** Melee Attack Roll: +5, reach 5 ft. Hit: 8 (1d10 + 3) Bludgeoning damage plus 10 (3d6) Necrotic damage. If the target is a creature, it is cursed. While cursed, the target can’t regain Hit Points, its Hit Point maximum doesn’t return to normal when finishing a Long Rest, and its Hit Point maximum decreases by 10 (3d6) every 24 hours that elapse. A creature dies and turns to dust if reduced to 0 Hit Points by this attack.
**Dreadful Glare.** Wisdom Saving Throw: DC 11, one creature the mummy can see within 60 feet. Failure: The target has the Frightened condition until the end of the mummy’s next turn. Success: The target is immune to this mummy’s Dreadful Glare for 24 hours.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 12, mod: 1, save: 3}
  cha: {score: 12, mod: 1, save: 1}
ac: 11
initiative: -1
hp: 58
max_hp: 58
hp_dice: 9d8+18
speed: 20 ft.
vulnerabilities: Fire
immunities: Necrotic, Poison; Charmed, Exhaustion, Frightened, Paralyzed, Poisoned
senses: Darkvision 60 ft.; Passive Perception 11
languages: Common plus two other languages
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Rotting Fist
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d10+3, type: bludgeoning}
  - {dice: 3d6, type: necrotic}
  reach: 5
save_actions:
- name: Dreadful Glare
  ability: wis
  dc: 11
  damage: []
  half_on_save: false
kind: Medium or Small Undead, Lawful Evil
```
