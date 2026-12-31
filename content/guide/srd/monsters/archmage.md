---
title: Archmage
type: monster
summary: 'Medium or Small Humanoid (Wizard), Neutral. CR 12, AC 17, HP 170. Attacks: Arcane Burst +9.'
---
### Traits
**Magic Resistance.** The archmage has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The archmage makes four Arcane Burst attacks.
**Arcane Burst.** Melee or Ranged Attack Roll: +9, reach 5 ft. or range 150 ft. Hit: 27 (4d10 + 5) Force damage.
**Spellcasting.** The archmage casts one of the following spells, using Intelligence as the spellcasting ability (spell save DC 17):
**At Will:** Detect Magic, Detect Thoughts, Disguise Self, Invisibility, Light, Mage Armor (included in AC), Mage Hand, Prestidigitation
**2/Day Each:** Fly, Lightning Bolt (level 7 version)
**1/Day Each:** Cone of Cold (level 9 version), Mind Blank
(cast before combat), Scrying, Teleport

### Bonus Actions
**Misty Step (3/Day).** The mage casts Misty Step, using the same spellcasting ability as Spellcasting.

### Reactions
**Protective Magic (3/Day).** The archmage casts Counterspell or Shield in response to the spell’s trigger, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 20, mod: 5, save: 9}
  wis: {score: 15, mod: 2, save: 6}
  cha: {score: 16, mod: 3, save: 3}
ac: 17
initiative: 7
hp: 170
max_hp: 170
hp_dice: 31d8+31
speed: 30 ft.
skills: Arcana +13, History +9, Perception +6
immunities: Psychic; Charmed (with Mind Blank)
gear: Wand
senses: Passive Perception 16
languages: Common plus five other languages
cr: 12
xp: 8000
proficiency: 4
attacks:
- name: Arcane Burst
  kind: melee or ranged
  bonus: 9
  damage:
  - {dice: 4d10+5, type: force}
  reach: 5
  range: [150, 150]
kind: Medium or Small Humanoid (Wizard), Neutral
```
