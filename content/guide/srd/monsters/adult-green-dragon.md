---
title: Adult Green Dragon
type: monster
summary: 'Huge Dragon (Chromatic), Lawful Evil. CR 15, AC 19, HP 207. Attacks: Rend +11.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast Mind Spike (level 3 version).
**Rend.** Melee Attack Roll: +11, reach 10 ft. Hit: 15 (2d8 + 6) Slashing damage plus 7 (2d6) Poison damage.
**Poison Breath (Recharge 5–6).** Constitution Saving Throw: DC 18, each creature in a 60-foot Cone. Failure: 56 (16d6) Poison damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 17):
**At Will:** Detect Magic, Mind Spike (level 3 version)
**1/Day:** Geas

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Mind Invasion.** The dragon uses Spellcasting to cast Mind Spike (level 3 version).
**Noxious Miasma.** Constitution Saving Throw: DC 17, each creature in a 20-foot-radius Sphere centered on a point the dragon can see within 90 feet. Failure: 7 (2d6) Poison damage, and the target takes a −2 penalty to AC until the end of its next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 12, mod: 1, save: 6}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 15, mod: 2, save: 7}
  cha: {score: 18, mod: 4, save: 4}
ac: 19
initiative: 11
hp: 207
max_hp: 207
hp_dice: 18d12+90
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Deception +9, Perception +12, Persuasion +9, Stealth +6
immunities: Poison; Poisoned
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 22
languages: Common, Draconic
cr: 15
xp: 13000
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 11
  damage:
  - {dice: 2d8+6, type: slashing}
  - {dice: 2d6, type: poison}
  reach: 10
save_actions:
- name: Poison Breath (Recharge 5–6)
  ability: con
  dc: 18
  damage:
  - {dice: 16d6, type: poison}
  half_on_save: true
- name: Noxious Miasma
  ability: con
  dc: 17
  damage:
  - {dice: 2d6, type: poison}
  half_on_save: false
kind: Huge Dragon (Chromatic), Lawful Evil
```
