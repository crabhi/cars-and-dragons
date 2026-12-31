---
title: Azer Sentinel
type: monster
summary: 'Medium Elemental, Lawful Neutral. CR 2, AC 17, HP 39. Attacks: Burning Hammer +5.'
---
### Traits
**Fire Aura.** At the end of each of the azer’s turns, each creature of the azer’s choice in a 5-foot Emanation originating from the azer takes 5 (1d10) Fire damage unless the azer has the Incapacitated condition.
**Illumination.** The azer sheds Bright Light in a 10-foot radius and Dim Light for an additional 10 feet.

### Actions
**Burning Hammer.** Melee Attack Roll: +5, reach 5 ft. Hit: 8 (1d10 + 3) Bludgeoning damage plus 3 (1d6) Fire damage.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 4}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 10, mod: 0, save: 0}
ac: 17
initiative: 1
hp: 39
max_hp: 39
hp_dice: 6d8+12
speed: 30 ft.
immunities: Fire, Poison; Poisoned
senses: Passive Perception 11
languages: Primordial (Ignan)
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Burning Hammer
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d10+3, type: bludgeoning}
  - {dice: 1d6, type: fire}
  reach: 5
kind: Medium Elemental, Lawful Neutral
```
