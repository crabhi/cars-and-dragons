---
title: Mage
type: monster
summary: 'Medium or Small Humanoid (Wizard), Neutral. CR 6, AC 15, HP 81. Attacks: Arcane Burst +6.'
---
### Actions
**Multiattack.** The mage makes three Arcane Burst attacks.
**Arcane Burst.** Melee or Ranged Attack Roll: +6, reach 5 ft. or range 120 ft. Hit: 16 (3d8 + 3) Force damage.
**Spellcasting.** The mage casts one of the following spells, using Intelligence as the spellcasting ability (spell save DC 14):
**At Will:** Detect Magic, Light, Mage Armor (included in AC), Mage Hand, Prestidigitation
**2/Day Each:** Fireball (level 4 version), Invisibility
**1/Day Each:** Cone of Cold, Fly

### Bonus Actions
**Misty Step (3/Day).** The mage casts Misty Step, using the same spellcasting ability as Spellcasting.

### Reactions
**Protective Magic (3/Day).** The mage casts Counterspell or Shield in response to the spell’s trigger, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 9, mod: -1, save: -1}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 17, mod: 3, save: 6}
  wis: {score: 12, mod: 1, save: 4}
  cha: {score: 11, mod: 0, save: 0}
ac: 15
initiative: 2
hp: 81
max_hp: 81
hp_dice: 18d8
speed: 30 ft.
skills: Arcana +6, History +6, Perception +4
gear: Wand
senses: Passive Perception 14
languages: Common plus three other languages
cr: 6
xp: 2300
proficiency: 3
attacks:
- name: Arcane Burst
  kind: melee or ranged
  bonus: 6
  damage:
  - {dice: 3d8+3, type: force}
  reach: 5
  range: [120, 120]
kind: Medium or Small Humanoid (Wizard), Neutral
```
