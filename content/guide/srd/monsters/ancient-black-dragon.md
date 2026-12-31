---
title: Ancient Black Dragon
type: monster
summary: 'Gargantuan Dragon (Chromatic), Chaotic Evil. CR 21, AC 22, HP 367. Attacks: Rend +15.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast Acid Arrow (level 4 version).
**Rend.** Melee Attack Roll: +15, reach 15 ft. Hit: 17 (2d8 + 8) Slashing damage plus 9 (2d8) Acid damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 22, each creature in a 90-foot-long, 10-footwide Line. Failure: 67 (15d8) Acid damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 21, +13 to hit with spell attacks):
**At Will:** Acid Arrow (level 4 version), Detect Magic, Fear
**1/Day Each:** Create Undead, Speak with Dead, Vitriolic Sphere (level 5 version)

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Cloud of Insects.** Dexterity Saving Throw: DC 21, one creature the dragon can see within 120 feet. Failure: 33 (6d10) Poison damage, and the target has Disadvantage on saving throws to maintain Concentration until the end of its next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Frightful Presence.** The dragon uses Spellcasting to cast Fear. The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 27, mod: 8, save: 8}
  dex: {score: 14, mod: 2, save: 9}
  con: {score: 25, mod: 7, save: 7}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 9}
  cha: {score: 22, mod: 6, save: 6}
ac: 22
initiative: 16
hp: 367
max_hp: 367
hp_dice: 21d20+147
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Perception +16, Stealth +9
immunities: Acid
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 26
languages: Common, Draconic
cr: 21
xp: 33000
proficiency: 7
attacks:
- name: Rend
  kind: melee
  bonus: 15
  damage:
  - {dice: 2d8+8, type: slashing}
  - {dice: 2d8, type: acid}
  reach: 15
save_actions:
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 22
  damage:
  - {dice: 15d8, type: acid}
  half_on_save: true
- name: Cloud of Insects
  ability: dex
  dc: 21
  damage:
  - {dice: 6d10, type: poison}
  half_on_save: false
kind: Gargantuan Dragon (Chromatic), Chaotic Evil
```
