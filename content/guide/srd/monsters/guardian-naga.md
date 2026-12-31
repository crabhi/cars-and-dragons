---
title: Guardian Naga
type: monster
summary: 'Large Celestial, Lawful Good. CR 10, AC 18, HP 136. Attacks: Bite +8.'
---
### Traits
**Celestial Restoration.** If the naga dies, it returns to life in 1d6 days and regains all its Hit Points unless Dispel Evil and Good is cast on its remains.

### Actions
**Multiattack.** The naga makes two Bite attacks. It can replace any attack with a use of Poisonous Spittle.
**Bite.** Melee Attack Roll: +8, reach 10 ft. Hit: 17 (2d12 + 4) Piercing damage plus 22 (4d10) Poison damage.
**Poisonous Spittle.** Constitution Saving Throw: DC 16, one creature the naga can see within 60 feet. Failure: 31 (7d8) Poison damage, and the target has the Blinded condition until the start of the naga’s next turn. Success: Half damage only.
**Spellcasting.** The naga casts one of the following spells, requiring no Somatic or Material components and using Wisdom as the spellcasting ability (spell save DC 16):
**At Will:** Thaumaturgy
**1/Day Each:** Clairvoyance, Cure Wounds (level 6 version), Flame Strike (level 6 version), Geas, True Seeing

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 18, mod: 4, save: 8}
  con: {score: 16, mod: 3, save: 7}
  int: {score: 16, mod: 3, save: 7}
  wis: {score: 19, mod: 4, save: 8}
  cha: {score: 18, mod: 4, save: 8}
ac: 18
initiative: 4
hp: 136
max_hp: 136
hp_dice: 16d10+48
speed: 40 ft., Climb 40 ft., Swim 40 ft.
skills: Arcana +11, History +11, Religion +11
immunities: Poison; Charmed, Paralyzed, Poisoned, Restrained
senses: Darkvision 60 ft.; Passive Perception 14
languages: Celestial, Common
cr: 10
xp: 5900
proficiency: 4
attacks:
- name: Bite
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d12+4, type: piercing}
  - {dice: 4d10, type: poison}
  reach: 10
save_actions:
- name: Poisonous Spittle
  ability: con
  dc: 16
  damage:
  - {dice: 7d8, type: poison}
  half_on_save: true
kind: Large Celestial, Lawful Good
```
