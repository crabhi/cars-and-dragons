---
title: Young White Dragon
type: monster
summary: 'Large Dragon (Chromatic), Chaotic Evil. CR None, AC 17, HP 123. Attacks: Rend +7.'
---
### Traits
**Ice Walk.** The dragon can move across and climb icy surfaces without needing to make an ability check. Additionally, Difficult Terrain composed of ice or snow doesn’t cost it extra movement.

### Actions
**Multiattack.** The dragon makes three Rend attacks.
**Rend.** Melee Attack Roll: +7, reach 10 ft. Hit: 9 (2d4 + 4) Slashing damage plus 2 (1d4) Cold damage.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 15, each creature in a 30-foot Cone. Failure: 40 (9d8) Cold damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 3}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 6, mod: -2, save: 2}
  wis: {score: 11, mod: 0, save: 3}
  cha: {score: 12, mod: 1, save: 1}
ac: 17
initiative: 3
hp: 123
max_hp: 123
hp_dice: 13d10+52
speed: 40 ft., Burrow 20 ft., Fly 80 ft., Swim 40 ft.
skills: Perception +6, Stealth +3
immunities: Cold
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 16
languages: Common, Draconic
attacks:
- name: Rend
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d4+4, type: slashing}
  - {dice: 1d4, type: cold}
  reach: 10
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 15
  damage:
  - {dice: 9d8, type: cold}
  half_on_save: true
kind: Large Dragon (Chromatic), Chaotic Evil
```
