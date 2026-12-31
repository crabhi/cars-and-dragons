---
title: Adult Blue Dragon
type: monster
summary: 'Huge Dragon (Chromatic), Lawful Evil. CR 16, AC 19, HP 212. Attacks: Rend +12.'
---
### Traits
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast Shatter.
**Rend.** Melee Attack Roll: +12, reach 10 ft. Hit: 16 (2d8 + 7) Slashing damage plus 5 (1d10) Lightning damage.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 19, each creature in a 90-foot-long, 5-footwide Line. Failure: 60 (11d10) Lightning damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 18):
**At Will:** Detect Magic, Invisibility, Mage Hand, Shatter
**1/Day Each:** Scrying, Sending

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Cloaked Flight.** The dragon uses Spellcasting to cast Invisibility on itself, and it can fly up to half its Fly Speed. The dragon can’t take this action again until the start of its next turn.
**Sonic Boom.** The dragon uses Spellcasting to cast Shatter. The dragon can’t take this action again until the start of its next turn.
**Tail Swipe.** The dragon makes one Rend attack.

```yaml stats
abilities:
  str: {score: 25, mod: 7, save: 7}
  dex: {score: 10, mod: 0, save: 5}
  con: {score: 23, mod: 6, save: 6}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 7}
  cha: {score: 20, mod: 5, save: 5}
ac: 19
initiative: 10
hp: 212
max_hp: 212
hp_dice: 17d12+102
speed: 40 ft., Burrow 30 ft., Fly 80 ft.
skills: Perception +12, Stealth +5
immunities: Lightning
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 22
languages: Common, Draconic
cr: 16
xp: 15000
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 12
  damage:
  - {dice: 2d8+7, type: slashing}
  - {dice: 1d10, type: lightning}
  reach: 10
save_actions:
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 19
  damage:
  - {dice: 11d10, type: lightning}
  half_on_save: true
kind: Huge Dragon (Chromatic), Lawful Evil
```
