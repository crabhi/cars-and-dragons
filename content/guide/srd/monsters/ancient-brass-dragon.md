---
title: Ancient Brass Dragon
type: monster
summary: 'Gargantuan Dragon (Metallic), Chaotic Good. CR 20, AC 20, HP 332. Attacks: Rend +14.'
---
### Traits
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of (A) Sleep Breath or (B) Spellcasting to cast Scorching Ray (level 3 version).
**Rend.** Melee Attack Roll: +14, reach 15 ft. Hit: 19 (2d10 + 8) Slashing damage plus 7 (2d6) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 21, each creature in a 90-foot-long, 5-footwide Line. Failure: 58 (13d8) Fire damage. Success: Half damage.
**Sleep Breath.** Constitution Saving Throw: DC 21, each creature in a 90-foot Cone. Failure: The target has the Incapacitated condition until the end of its next turn, at which point it repeats the save. Second Failure: The target has the Unconscious condition for 10 minutes. This effect ends for the target if it takes damage or a creature within 5 feet of it takes an action to wake it.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 20):
**At Will:** Detect Magic, Minor Illusion, Scorching Ray (level 3 version), Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell), Speak with Animals
**1/Day Each:** Control Weather, Detect Thoughts

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Blazing Light.** The dragon uses Spellcasting to cast
Scorching Ray (level 3 version).
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.
**Scorching Sands.** Dexterity Saving Throw: DC 20, one creature the dragon can see within 120 feet. Failure: 36 (8d8) Fire damage, and the target’s Speed is halved until the end of its next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.

```yaml stats
abilities:
  str: {score: 27, mod: 8, save: 8}
  dex: {score: 10, mod: 0, save: 6}
  con: {score: 25, mod: 7, save: 7}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 8}
  cha: {score: 22, mod: 6, save: 6}
ac: 20
initiative: 12
hp: 332
max_hp: 332
hp_dice: 19d20+133
speed: 40 ft., Burrow 40 ft., Fly 80 ft.
skills: History +9, Perception +14, Persuasion +12, Stealth +6
immunities: Fire
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 24
languages: Common, Draconic
cr: 20
xp: 25000
proficiency: 6
attacks:
- name: Rend
  kind: melee
  bonus: 14
  damage:
  - {dice: 2d10+8, type: slashing}
  - {dice: 2d6, type: fire}
  reach: 15
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 21
  damage:
  - {dice: 13d8, type: fire}
  half_on_save: true
- name: Sleep Breath
  ability: con
  dc: 21
  damage: []
  half_on_save: false
- name: Scorching Sands
  ability: dex
  dc: 20
  damage:
  - {dice: 8d8, type: fire}
  half_on_save: false
kind: Gargantuan Dragon (Metallic), Chaotic Good
```
