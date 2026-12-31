---
title: Cultist Fanatic
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 2, AC 13, HP 44. Attacks: Pact Blade +4.'
---
### Actions
**Pact Blade.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Slashing damage plus 7 (2d6) Necrotic damage.
**Spellcasting.** The cultist casts one of the following spells, using Wisdom as the spellcasting ability (spell save DC 12, +4 to hit with spell attacks):
**At Will:** Light, Thaumaturgy
**2/Day:** Command
**1/Day:** Hold Person

### Bonus Actions
**Spiritual Weapon (2/Day).** The cultist casts the Spiritual Weapon spell, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 14, mod: 2, save: 4}
  cha: {score: 13, mod: 1, save: 1}
ac: 13
initiative: 2
hp: 44
max_hp: 44
hp_dice: 8d8+8
speed: 30 ft.
skills: Deception +3, Persuasion +3, Religion +2
gear: Holy Symbol, Leather Armor
senses: Passive Perception 12
languages: Common
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Pact Blade
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: slashing}
  - {dice: 2d6, type: necrotic}
  reach: 5
kind: Medium or Small Humanoid, Neutral
```
