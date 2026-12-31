---
title: Deva
type: monster
summary: 'Medium Celestial (Angel), Lawful Good. CR 10, AC 17, HP 229. Attacks: Holy Mace +8.'
---
### Traits
**Exalted Restoration.** If the deva dies outside Mount Celestia, its body disappears, and it gains a new body instantly, reviving with all its Hit Points somewhere in Mount Celestia.
**Magic Resistance.** The deva has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The deva makes two Holy Mace attacks.
**Holy Mace.** Melee Attack Roll: +8, reach 5 ft. Hit: 7 (1d6 + 4) Bludgeoning damage plus 18 (4d8) Radiant damage.
**Spellcasting.** The deva casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 17):
**At Will:** Detect Evil and Good, Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell)
**1/Day Each:** Commune, Raise Dead

### Bonus Actions
**Divine Aid (2/Day).** The deva casts Cure Wounds, Lesser Restoration, or Remove Curse, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 18, mod: 4, save: 4}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 17, mod: 3, save: 3}
  wis: {score: 20, mod: 5, save: 9}
  cha: {score: 20, mod: 5, save: 9}
ac: 17
initiative: 4
hp: 229
max_hp: 229
hp_dice: 27d8+108
speed: 30 ft., Fly 90 ft. (hover)
skills: Insight +9, Perception +9
resistances: Radiant
immunities: Charmed, Exhaustion, Frightened
senses: Darkvision 120 ft.; Passive Perception 19
languages: All; telepathy 120 ft.
cr: 10
xp: 5900
proficiency: 4
attacks:
- name: Holy Mace
  kind: melee
  bonus: 8
  damage:
  - {dice: 1d6+4, type: bludgeoning}
  - {dice: 4d8, type: radiant}
  reach: 5
kind: Medium Celestial (Angel), Lawful Good
```
