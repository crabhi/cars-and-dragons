---
title: Adult Black Dragon
type: monster
summary: 'Huge Dragon (Chromatic), Chaotic Evil. CR 14, AC 19, HP 195. Attacks: Rend +11.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast Acid Arrow (level 3 version).
**Rend.** Melee Attack Roll: +11, reach 10 ft. Hit: 13 (2d6 + 6) Slashing damage plus 4 (1d8) Acid damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 18, each creature in a 60-foot-long, 5-footwide Line. Failure: 54 (12d8) Acid damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 17, +9 to hit with spell attacks):
**At Will:** Acid Arrow (level 3 version), Detect Magic, Fear
**1/Day Each:** Speak with Dead, Vitriolic Sphere

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Cloud of Insects.** Dexterity Saving Throw: DC 17, one creature the dragon can see within 120 feet. Failure: 22 (4d10) Poison damage, and the target has Disadvantage on saving throws to maintain Concentration until the end of its next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Frightful Presence.** The dragon uses Spellcasting to cast Fear. The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 14, mod: 2, save: 7}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 13, mod: 1, save: 6}
  cha: {score: 19, mod: 4, save: 4}
ac: 19
initiative: 12
hp: 195
max_hp: 195
hp_dice: 17d12+85
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Perception +11, Stealth +7
immunities: Acid
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 21
languages: Common, Draconic
cr: 14
xp: 11500
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 11
  damage:
  - {dice: 2d6+6, type: slashing}
  - {dice: 1d8, type: acid}
  reach: 10
save_actions:
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 18
  damage:
  - {dice: 12d8, type: acid}
  half_on_save: true
- name: Cloud of Insects
  ability: dex
  dc: 17
  damage:
  - {dice: 4d10, type: poison}
  half_on_save: false
kind: Huge Dragon (Chromatic), Chaotic Evil
```
