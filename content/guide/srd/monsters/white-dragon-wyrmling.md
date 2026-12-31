---
title: White Dragon Wyrmling
type: monster
summary: 'Medium Dragon (Chromatic), Chaotic Evil. CR None, AC 16, HP 32. Attacks: Rend +4.'
---
### Traits
**Ice Walk.** The dragon can move across and climb icy surfaces without needing to make an ability check. Additionally, Difficult Terrain composed of ice or snow doesn’t cost it extra movement.

### Actions
**Multiattack.** The dragon makes two Rend attacks.
**Rend.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Slashing damage plus 2 (1d4) Cold damage.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 12, each creature in a 15-foot Cone. Failure: 22 (5d8) Cold damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 10, mod: 0, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 10, mod: 0, save: 2}
  cha: {score: 11, mod: 0, save: 0}
ac: 16
initiative: 2
hp: 32
max_hp: 32
hp_dice: 5d8+10
speed: 30 ft., Burrow 15 ft., Fly 60 ft., Swim 30 ft.
skills: Perception +4, Stealth +2
immunities: Cold
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 14
languages: Draconic
attacks:
- name: Rend
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: slashing}
  - {dice: 1d4, type: cold}
  reach: 5
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 12
  damage:
  - {dice: 5d8, type: cold}
  half_on_save: true
kind: Medium Dragon (Chromatic), Chaotic Evil
```
