---
title: Magmin
type: monster
summary: 'Small Elemental, Chaotic Neutral. CR 1/2, AC 14, HP 13. Attacks: Touch +4.'
---
### Traits
**Death Burst.** The magmin explodes when it dies. Dexterity Saving Throw: DC 11, each creature in a 10-foot Emanation originating from the magmin. Failure: 7 (2d6) Fire damage. Success: Half damage.

### Actions
**Touch.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (2d4 + 2) Fire damage. If the target is a creature or a flammable object that isn’t being worn or carried, it starts burning.

### Bonus Actions
**Ignited Illumination.** The magmin sets itself ablaze or extinguishes its flames. While ablaze, the magmin sheds Bright Light in a 10-foot radius and Dim Light for an additional 10 feet.

```yaml stats
abilities:
  str: {score: 7, mod: -2, save: -2}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 14
initiative: 2
hp: 13
max_hp: 13
hp_dice: 3d6+3
speed: 30 ft.
immunities: Fire
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Ignan)
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Touch
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d4+2, type: fire}
  reach: 5
kind: Small Elemental, Chaotic Neutral
```
