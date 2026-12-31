---
title: Salamander
type: monster
summary: 'Large Elemental, Neutral Evil. CR 5, AC 15, HP 90. Attacks: Flame Spear +7.'
---
### Traits
**Fire Aura.** At the end of each of the salamander’s turns, each creature of the salamander’s choice in a 5-foot Emanation originating from the salamander takes 7 (2d6) Fire damage.

### Actions
**Multiattack.** The salamander makes two Flame Spear attacks. It can replace one attack with a use of Constrict.
**Flame Spear.** Melee or Ranged Attack Roll: +7, reach 5 ft. or range 20/60 ft. Hit: 13 (2d8 + 4) Piercing damage plus 7 (2d6) Fire damage. Hit or Miss: The spear magically returns to the salamander’s hand immediately after a ranged attack.
**Constrict.** Strength Saving Throw: DC 15, one Large or smaller creature the salamander can see within 10 feet. Failure: 11 (2d6 + 4) Bludgeoning damage plus 7 (2d6) Fire damage. The target has the Grappled condition (es-
cape DC 14), and it has the Restrained condition until the grapple ends.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 12, mod: 1, save: 1}
ac: 15
initiative: 2
hp: 90
max_hp: 90
hp_dice: 12d10+24
speed: 30 ft., Climb 30 ft.
vulnerabilities: Cold
immunities: Fire
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Ignan)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Flame Spear
  kind: melee or ranged
  bonus: 7
  damage:
  - {dice: 2d8+4, type: piercing}
  - {dice: 2d6, type: fire}
  reach: 5
  range: [20, 60]
save_actions:
- name: Constrict
  ability: str
  dc: 15
  damage:
  - {dice: 2d6+4, type: bludgeoning}
  - {dice: 2d6, type: fire}
  half_on_save: false
kind: Large Elemental, Neutral Evil
```
