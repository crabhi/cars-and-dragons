---
title: Sprite
type: monster
summary: 'Tiny Fey, Neutral Good. CR 1/4, AC 15, HP 10. Attacks: Needle Sword +6, Enchanting Bow +6.'
---
### Actions
**Needle Sword.** Melee Attack Roll: +6, reach 5 ft. Hit: 6 (1d4 + 4) Piercing damage.
**Enchanting Bow.** Ranged Attack Roll: +6, range 40/160 ft. Hit: 1 Piercing damage, and the target has the Charmed condition until the start of the sprite’s next turn.
**Heart Sight.** Charisma Saving Throw: DC 10, one creature within 5 feet the sprite can see (Celestials, Fiends, and Undead automatically fail the save). Failure: The sprite knows the target’s emotions and alignment.
**Invisibility.** The sprite casts Invisibility on itself, requiring no spell components and using Charisma as the spellcasting ability.

```yaml stats
abilities:
  str: {score: 3, mod: -4, save: -4}
  dex: {score: 18, mod: 4, save: 4}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 11, mod: 0, save: 0}
ac: 15
initiative: 4
hp: 10
max_hp: 10
hp_dice: 4d4
speed: 10 ft., Fly 40 ft.
skills: Perception +3, Stealth +8
senses: Passive Perception 13
languages: Common, Elvish, Sylvan
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Needle Sword
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d4+4, type: piercing}
  reach: 5
- name: Enchanting Bow
  kind: ranged
  bonus: 6
  damage:
  - {dice: '1', type: piercing}
  range: [40, 160]
save_actions:
- name: Heart Sight
  ability: cha
  dc: 10
  damage: []
  half_on_save: false
kind: Tiny Fey, Neutral Good
```
