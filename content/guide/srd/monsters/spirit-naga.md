---
title: Spirit Naga
type: monster
summary: 'Large Fiend, Chaotic Evil. CR 8, AC 17, HP 135. Attacks: Bite +7, Necrotic Ray +6.'
---
### Traits
**Fiendish Restoration.** If it dies, the naga returns to life in 1d6 days and regains all its Hit Points. Only a Wish spell can prevent this trait from functioning.

### Actions
**Multiattack.** The naga makes three attacks, using Bite or Necrotic Ray in any combination.
**Bite.** Melee Attack Roll: +7, reach 10 ft. Hit: 7 (1d6 + 4) Piercing damage plus 14 (4d6) Poison damage.
**Necrotic Ray.** Ranged Attack Roll: +6, range 60 ft. Hit: 21 (6d6) Necrotic damage.
**Spellcasting.** The naga casts one of the following spells, requiring no Somatic or Material components and using Intelligence as the spellcasting ability (spell save DC 14):
**At Will:** Detect Magic, Mage Hand, Minor Illusion, Water Breathing
**2/Day Each:** Detect Thoughts, Dimension Door, Hold Person (level 3 version), Lightning Bolt (level 4 version)

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 17, mod: 3, save: 6}
  con: {score: 14, mod: 2, save: 5}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 5}
  cha: {score: 16, mod: 3, save: 6}
ac: 17
initiative: 3
hp: 135
max_hp: 135
hp_dice: 18d10+36
speed: 40 ft.
immunities: Poison; Charmed, Poisoned
senses: Darkvision 60 ft.; Passive Perception 12
languages: Abyssal, Common
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d6+4, type: piercing}
  - {dice: 4d6, type: poison}
  reach: 10
- name: Necrotic Ray
  kind: ranged
  bonus: 6
  damage:
  - {dice: 6d6, type: necrotic}
  range: [60, 60]
kind: Large Fiend, Chaotic Evil
```
