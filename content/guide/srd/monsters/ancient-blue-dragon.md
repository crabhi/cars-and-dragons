---
title: Ancient Blue Dragon
type: monster
summary: 'Gargantuan Dragon (Chromatic), Lawful Evil. CR 23, AC 22, HP 481. Attacks: Rend +16.'
---
### Traits
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast Shatter (level 3 version).
**Rend.** Melee Attack Roll: +16, reach 15 ft. Hit: 18 (2d8 + 9) Slashing damage plus 11 (2d10) Lightning damage.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 23, each creature in a 120-foot-long, 10-foot-wide Line. Failure: 88 (16d10) Lightning damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 22):
**At Will:** Detect Magic, Invisibility, Mage Hand, Shatter (level 3 version)
**1/Day Each:** Scrying, Sending

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Cloaked Flight.** The dragon uses Spellcasting to cast Invisibility on itself, and it can fly up to half its Fly Speed. The dragon can’t take this action again until the start of its next turn.
**Sonic Boom.** The dragon uses Spellcasting to cast Shatter (level 3 version). The dragon can’t take this action again until the start of its next turn.
**Tail Swipe.** The dragon makes one Rend attack.

```yaml stats
abilities:
  str: {score: 29, mod: 9, save: 9}
  dex: {score: 10, mod: 0, save: 7}
  con: {score: 27, mod: 8, save: 8}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 17, mod: 3, save: 10}
  cha: {score: 25, mod: 7, save: 7}
ac: 22
initiative: 14
hp: 481
max_hp: 481
hp_dice: 26d20+208
speed: 40 ft., Burrow 40 ft., Fly 80 ft.
skills: Perception +17, Stealth +7
immunities: Lightning
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 27
languages: Common, Draconic
cr: 23
xp: 50000
proficiency: 7
attacks:
- name: Rend
  kind: melee
  bonus: 16
  damage:
  - {dice: 2d8+9, type: slashing}
  - {dice: 2d10, type: lightning}
  reach: 15
save_actions:
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 23
  damage:
  - {dice: 16d10, type: lightning}
  half_on_save: true
kind: Gargantuan Dragon (Chromatic), Lawful Evil
```
