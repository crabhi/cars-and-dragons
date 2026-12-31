---
title: Ancient Red Dragon
type: monster
summary: 'Gargantuan Dragon (Chromatic), Chaotic Evil. CR 24, AC 22, HP 507. Attacks: Rend +17.'
---
### Traits
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast Scorching Ray (level 3 version).
**Rend.** Melee Attack Roll: +17, reach 15 ft. Hit: 19 (2d8 + 10) Slashing damage plus 10 (3d6) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 24, each creature in a 90-foot Cone. Failure: 91 (26d6) Fire damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 23, +15 to hit with spell attacks):
**At Will:** Command (level 2 version), Detect Magic, Scorching Ray (level 3 version)
**1/Day Each:** Fireball (level 6 version), Scrying

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Commanding Presence.** The dragon uses Spellcasting to cast Command (level 2 version). The dragon can’t take this action again until the start of its next turn.
**Fiery Rays.** The dragon uses Spellcasting to cast Scorching Ray (level 3 version). The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 30, mod: 10, save: 10}
  dex: {score: 10, mod: 0, save: 7}
  con: {score: 29, mod: 9, save: 9}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 15, mod: 2, save: 9}
  cha: {score: 27, mod: 8, save: 8}
ac: 22
initiative: 14
hp: 507
max_hp: 507
hp_dice: 26d20+234
speed: 40 ft., Climb 40 ft., Fly 80 ft.
skills: Perception +16, Stealth +7
immunities: Fire
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 26
languages: Common, Draconic
cr: 24
xp: 62000
proficiency: 7
attacks:
- name: Rend
  kind: melee
  bonus: 17
  damage:
  - {dice: 2d8+10, type: slashing}
  - {dice: 3d6, type: fire}
  reach: 15
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 24
  damage:
  - {dice: 26d6, type: fire}
  half_on_save: true
kind: Gargantuan Dragon (Chromatic), Chaotic Evil
```
