---
title: Solar
type: monster
summary: 'Large Celestial (Angel), Lawful Good. CR 21, AC 21, HP 297. Attacks: Flying Sword +15.'
---
### Traits
**Divine Awareness.** The solar knows if it hears a lie.
**Exalted Restoration.** If the solar dies outside Mount Celestia, its body disappears, and it gains a new body instantly, reviving with all its Hit Points somewhere in Mount Celestia.
**Legendary Resistance (4/Day).** If the solar fails a saving throw, it can choose to succeed instead.
**Magic Resistance.** The solar has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The solar makes two Flying Sword attacks. It can replace one attack with a use of Slaying Bow.
**Flying Sword.** Melee or Ranged Attack Roll: +15, reach 10 ft. or range 120 ft. Hit: 22 (4d6 + 8) Slashing damage plus 36 (8d8) Radiant damage. Hit or Miss: The sword magically returns to the solar’s hand or hovers within 5 feet of the solar immediately after a ranged attack.
**Slaying Bow.** Dexterity Saving Throw: DC 21, one creature the solar can see within 600 feet. Failure: If the creature has 100 Hit Points or fewer, it dies. It otherwise takes 24 (4d8 + 6) Piercing damage plus 36 (8d8) Radiant damage.
**Spellcasting.** The solar casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 25):
**At Will:** Detect Evil and Good
**1/Day Each:** Commune, Control Weather, Dispel Evil and Good, Resurrection

### Bonus Actions
**Divine Aid (3/Day).** The solar casts Cure Wounds (level 2 version), Lesser Restoration, or Remove Curse, using the same spellcasting ability as Spellcasting.

### Legendary Actions
Legendary Action Uses: 3. Immediately after another creature’s turn, the solar can expend a use to take one of the following actions. The solar regains all expended uses at the start of each of its turns.
**Blinding Gaze.** Constitution Saving Throw: DC 25, one creature the solar can see within 120 feet. Failure: The target has the Blinded condition for 1 minute. Failure or Success: The solar can’t take this action again until the start of its next turn.
**Radiant Teleport.** The solar teleports up to 60 feet to an unoccupied space it can see. Dexterity Saving Throw: DC 25, each creature in a 10-foot Emanation originating from the solar at its destination space. Failure: 11 (2d10) Radiant damage. Success: Half damage.

```yaml stats
abilities:
  str: {score: 26, mod: 8, save: 8}
  dex: {score: 22, mod: 6, save: 6}
  con: {score: 26, mod: 8, save: 8}
  int: {score: 25, mod: 7, save: 7}
  wis: {score: 25, mod: 7, save: 7}
  cha: {score: 30, mod: 10, save: 10}
ac: 21
initiative: 20
hp: 297
max_hp: 297
hp_dice: 22d10+176
speed: 50 ft., Fly 150 ft. (hover)
skills: Perception +14
immunities: Poison, Radiant; Charmed, Exhaustion, Frightened, Poisoned
senses: Truesight 120 ft.; Passive Perception 24
languages: All; telepathy 120 ft.
cr: 21
xp: 33000
proficiency: 7
attacks:
- name: Flying Sword
  kind: melee or ranged
  bonus: 15
  damage:
  - {dice: 4d6+8, type: slashing}
  - {dice: 8d8, type: radiant}
  reach: 10
  range: [120, 120]
save_actions:
- name: Slaying Bow
  ability: dex
  dc: 21
  damage:
  - {dice: 4d8+6, type: piercing}
  - {dice: 8d8, type: radiant}
  half_on_save: false
- name: Blinding Gaze
  ability: con
  dc: 25
  damage: []
  half_on_save: false
kind: Large Celestial (Angel), Lawful Good
```
