---
title: Adult Red Dragon
type: monster
summary: 'Huge Dragon (Chromatic), Chaotic Evil. CR 17, AC 19, HP 256. Attacks: Rend +14.'
---
### Traits
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast
Scorching Ray.
**Rend.** Melee Attack Roll: +14, reach 10 ft. Hit: 13 (1d10 + 8) Slashing damage plus 5 (2d4) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 21, each creature in a 60-foot Cone. Failure: 59 (17d6) Fire damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 20, +12 to hit with spell attacks):
**At Will:** Command (level 2 version), Detect Magic, Scorching Ray
**1/Day:** Fireball

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Commanding Presence.** The dragon uses Spellcasting to cast Command (level 2 version). The dragon can’t take this action again until the start of its next turn.
**Fiery Rays.** The dragon uses Spellcasting to cast Scorching Ray. The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 27, mod: 8, save: 8}
  dex: {score: 10, mod: 0, save: 6}
  con: {score: 25, mod: 7, save: 7}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 13, mod: 1, save: 7}
  cha: {score: 23, mod: 6, save: 6}
ac: 19
initiative: 12
hp: 256
max_hp: 256
hp_dice: 19d12+133
speed: 40 ft., Climb 40 ft., Fly 80 ft.
skills: Perception +13, Stealth +6
immunities: Fire
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 23
languages: Common, Draconic
cr: 17
xp: 18000
proficiency: 6
attacks:
- name: Rend
  kind: melee
  bonus: 14
  damage:
  - {dice: 1d10+8, type: slashing}
  - {dice: 2d4, type: fire}
  reach: 10
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 21
  damage:
  - {dice: 17d6, type: fire}
  half_on_save: true
kind: Huge Dragon (Chromatic), Chaotic Evil
```
