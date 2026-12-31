---
title: Planetar
type: monster
summary: 'Large Celestial (Angel), Lawful Good. CR 16, AC 19, HP 262. Attacks: Radiant Sword +12.'
---
### Traits
**Divine Awareness.** The planetar knows if it hears a lie.
**Exalted Restoration.** If the planetar dies outside Mount Celestia, its body disappears, and it gains a new body instantly, reviving with all its Hit Points somewhere in Mount Celestia.
**Magic Resistance.** The planetar has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The planetar makes three Radiant Sword attacks or uses Holy Burst twice.
**Radiant Sword.** Melee Attack Roll: +12, reach 10 ft. Hit: 14 (2d6 + 7) Slashing damage plus 18 (4d8) Radiant damage.
**Holy Burst.** Dexterity Saving Throw: DC 20, each enemy in a 20-foot-radius Sphere centered on a point the planetar can see within 120 feet. Failure: 24 (7d6) Radiant damage. Success: Half damage.
**Spellcasting.** The planetar casts one of the following spells, requiring no Material components and using Charisma as spellcasting ability (spell save DC 20):
**At Will:** Detect Evil and Good
**1/Day Each:** Commune, Control Weather, Dispel Evil and Good, Raise Dead

### Bonus Actions
**Divine Aid (2/Day).** The planetar casts Cure Wounds, Invisibility, Lesser Restoration, or Remove Curse, using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 24, mod: 7, save: 12}
  dex: {score: 20, mod: 5, save: 5}
  con: {score: 24, mod: 7, save: 12}
  int: {score: 19, mod: 4, save: 4}
  wis: {score: 22, mod: 6, save: 11}
  cha: {score: 25, mod: 7, save: 12}
ac: 19
initiative: 10
hp: 262
max_hp: 262
hp_dice: 21d10+147
speed: 40 ft., Fly 120 ft. (hover)
skills: Perception +11
resistances: Radiant
immunities: Charmed, Exhaustion, Frightened
senses: Truesight 120 ft.; Passive Perception 21
languages: All; telepathy 120 ft.
cr: 16
xp: 15000
proficiency: 5
attacks:
- name: Radiant Sword
  kind: melee
  bonus: 12
  damage:
  - {dice: 2d6+7, type: slashing}
  - {dice: 4d8, type: radiant}
  reach: 10
save_actions:
- name: Holy Burst
  ability: dex
  dc: 20
  damage:
  - {dice: 7d6, type: radiant}
  half_on_save: true
kind: Large Celestial (Angel), Lawful Good
```
