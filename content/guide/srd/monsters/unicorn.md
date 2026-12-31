---
title: Unicorn
type: monster
summary: 'Large Celestial, Lawful Good. CR 5, AC 12, HP 97. Attacks: Hooves +7, Radiant Horn +7.'
---
### Traits
**Legendary Resistance (3/Day).** If the unicorn fails a saving throw, it can choose to succeed instead.
**Magic Resistance.** The unicorn has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The unicorn makes one Hooves attack and one Radiant Horn attack.
**Hooves.** Melee Attack Roll: +7, reach 5 ft. Hit: 11 (2d6 + 4) Bludgeoning damage.
**Radiant Horn.** Melee Attack Roll: +7, reach 5 ft. Hit: 9 (1d10 + 4) Radiant damage.
**Spellcasting.** The unicorn casts one of the following spells, requiring no spell components and using Charisma as the spellcasting ability (spell save DC 14):
**At Will:** Detect Evil and Good, Druidcraft
**1/Day Each:** Calm Emotions, Dispel Evil and Good, Entangle, Pass without Trace, Word of Recall

### Bonus Actions
**Unicorn’s Blessing (3/Day).** The unicorn touches another creature with its horn and casts Cure Wounds or Lesser Restoration on that creature, using the same spellcasting ability as Spellcasting.

### Legendary Actions
Legendary Action Uses: 3. Immediately after another creature’s turn, the unicorn can expend a use to take one of the following actions. The unicorn regains all expended uses at the start of each of its turns.
**Charging Horn.** The unicorn moves up to half its Speed without provoking Opportunity Attacks, and it makes one Radiant Horn attack.
**Shimmering Shield.** The unicorn targets itself or one creature it can see within 60 feet of itself. The target gains 10 (3d6) Temporary Hit Points, and its AC increases by 2 until the end of the unicorn’s next turn. The unicorn can’t take this action again until the start of its next turn.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 17, mod: 3, save: 3}
  cha: {score: 16, mod: 3, save: 3}
ac: 12
initiative: 8
hp: 97
max_hp: 97
hp_dice: 13d10+26
speed: 50 ft.
immunities: Poison; Charmed, Paralyzed, Poisoned
senses: Darkvision 60 ft.; Passive Perception 13
languages: Celestial, Elvish, Sylvan; telepathy 120 ft.
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Hooves
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: bludgeoning}
  reach: 5
- name: Radiant Horn
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d10+4, type: radiant}
  reach: 5
kind: Large Celestial, Lawful Good
```
