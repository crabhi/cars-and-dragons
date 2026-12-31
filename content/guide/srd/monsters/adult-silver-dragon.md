---
title: Adult Silver Dragon
type: monster
summary: 'Huge Dragon (Metallic), Lawful Good. CR 16, AC 19, HP 216. Attacks: Rend +13.'
---
### Traits
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of (A) Paralyzing Breath or (B) Spellcasting to cast Ice Knife.
**Rend.** Melee Attack Roll: +13, reach 10 ft. Hit: 17 (2d8 + 8) Slashing damage plus 4 (1d8) Cold damage.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 20, each creature in a 60-foot Cone. Failure: 54 (12d8) Cold damage. Success: Half damage.
**Paralyzing Breath.** Constitution Saving Throw: DC 20, each creature in a 60-foot Cone. First Failure: The target has the Incapacitated condition until the end of its next turn, when it repeats the save. Second Failure: The target has the Paralyzed condition, and it repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 19, +11 to hit with spell attacks):
**At Will:** Detect Magic, Hold Monster, Ice Knife, Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell)
**1/Day Each:** Ice Storm (level 5 version), Zone of Truth

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Chill.** The dragon uses Spellcasting to cast Hold Monster. The dragon can’t take this action again until the start of its next turn.
**Cold Gale.** Dexterity Saving Throw: DC 19, each creature in a 60-foot-long, 10-foot-wide Line. Failure: 14 (4d6) Cold damage, and the target is pushed up to 30 feet straight away from the dragon. Success: Half damage only. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 27, mod: 8, save: 8}
  dex: {score: 10, mod: 0, save: 5}
  con: {score: 25, mod: 7, save: 7}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 13, mod: 1, save: 6}
  cha: {score: 22, mod: 6, save: 6}
ac: 19
initiative: 10
hp: 216
max_hp: 216
hp_dice: 16d12+112
speed: 40 ft., Fly 80 ft.
skills: History +8, Perception +11, Stealth +5
immunities: Cold
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 21
languages: Common, Draconic
cr: 16
xp: 15000
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 13
  damage:
  - {dice: 2d8+8, type: slashing}
  - {dice: 1d8, type: cold}
  reach: 10
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 20
  damage:
  - {dice: 12d8, type: cold}
  half_on_save: true
- name: Paralyzing Breath
  ability: con
  dc: 20
  damage: []
  half_on_save: false
- name: Cold Gale
  ability: dex
  dc: 19
  damage:
  - {dice: 4d6, type: cold}
  half_on_save: true
kind: Huge Dragon (Metallic), Lawful Good
```
