---
title: Sphinx of Valor
type: monster
summary: 'Large Celestial, Lawful Neutral. CR 17, AC 17, HP 199. Attacks: Claw +12.'
---
### Traits
**Inscrutable.** No magic can observe the sphinx remotely or detect its thoughts without its permission. Wisdom (Insight) checks made to ascertain its intentions or sincerity are made with Disadvantage.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the sphinx fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The sphinx makes two Claw attacks and uses Roar.
**Claw.** Melee Attack Roll: +12, reach 5 ft. Hit: 20 (4d6 + 6) Slashing damage.
**Roar (3/Day).** The sphinx emits a magical roar. Whenever it roars, the roar has a different effect, as detailed below (the sequence resets when it takes a Long Rest):
**First Roar.** Wisdom Saving Throw: DC 20, each enemy in a 500-foot Emanation originating from the sphinx. Failure: The target has the Frightened condition for 1 minute.
**Second Roar.** Wisdom Saving Throw: DC 20, each enemy in a 500-foot Emanation originating from the sphinx. Failure: The target has the Paralyzed condition, and it repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.
**Third Roar.** Constitution Saving Throw: DC 20, each enemy in a 500-foot Emanation originating from the sphinx. Failure: 44 (8d10) Thunder damage, and the target has the Prone condition. Success: Half damage only.
**Spellcasting.** The sphinx casts one of the following spells, requiring no Material components and using Wisdom as the spellcasting ability (spell save DC 20):
**At Will:** Detect Evil and Good, Thaumaturgy
**1/Day Each:** Detect Magic, Dispel Magic, Greater Restoration, Heroes’ Feast, Zone of Truth

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the sphinx can expend a use to take one of the following actions. The sphinx regains all expended uses at the start of each of its turns.
**Arcane Prowl.** The sphinx can teleport up to 30 feet to an unoccupied space it can see, and it makes one Claw attack.
**Weight of Years.** Constitution Saving Throw: DC 16, one creature the sphinx can see within 120 feet. Failure: The target gains 1 Exhaustion level. While the target has any Exhaustion levels, it appears 3d10 years older. Failure or Success: The sphinx can’t take this action again until the start of its next turn.

```yaml stats
abilities:
  str: {score: 22, mod: 6, save: 6}
  dex: {score: 10, mod: 0, save: 6}
  con: {score: 20, mod: 5, save: 11}
  int: {score: 16, mod: 3, save: 9}
  wis: {score: 23, mod: 6, save: 12}
  cha: {score: 18, mod: 4, save: 4}
ac: 17
initiative: 12
hp: 199
max_hp: 199
hp_dice: 19d10+95
speed: 40 ft., Fly 60 ft.
skills: Arcana +9, Perception +12, Religion +15
resistances: Necrotic, Radiant
immunities: Psychic; Charmed, Frightened
senses: Truesight 120 ft.; Passive Perception 22
languages: Celestial, Common
cr: 17
xp: 18000
proficiency: 6
attacks:
- name: Claw
  kind: melee
  bonus: 12
  damage:
  - {dice: 4d6+6, type: slashing}
  reach: 5
save_actions:
- name: First Roar
  ability: wis
  dc: 20
  damage: []
  half_on_save: false
- name: Second Roar
  ability: wis
  dc: 20
  damage: []
  half_on_save: false
- name: Third Roar
  ability: con
  dc: 20
  damage:
  - {dice: 8d10, type: thunder}
  half_on_save: true
- name: Weight of Years
  ability: con
  dc: 16
  damage: []
  half_on_save: false
kind: Large Celestial, Lawful Neutral
```
