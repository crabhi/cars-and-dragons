---
title: Giant Owl
type: monster
summary: 'Large Celestial, Neutral. CR 1/4, AC 12, HP 19. Attacks: Talons +4.'
---
### Traits
**Flyby.** The owl doesn’t provoke an Opportunity Attack when it flies out of an enemy’s reach.

### Actions
**Talons.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (1d10 + 2) Slashing damage.
**Spellcasting.** The owl casts one of the following spells, requiring no spell components and using Wisdom as the spellcasting ability:
**At Will:** Detect Evil and Good, Detect Magic
**1/Day:** Clairvoyance

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 14, mod: 2, save: 4}
  cha: {score: 10, mod: 0, save: 0}
ac: 12
initiative: 2
hp: 19
max_hp: 19
hp_dice: 3d10+3
speed: 5 ft., Fly 60 ft.
skills: Perception +6, Stealth +6
resistances: Necrotic, Radiant
senses: Darkvision 120 ft.; Passive Perception 16
languages: Celestial; understands Common, Elvish, and Sylvan but can’t speak them
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Talons
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d10+2, type: slashing}
  reach: 5
kind: Large Celestial, Neutral
```
