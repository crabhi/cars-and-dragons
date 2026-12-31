---
title: Adult Brass Dragon
type: monster
summary: 'Huge Dragon (Metallic), Chaotic Good. CR 13, AC 18, HP 172. Attacks: Rend +11.'
---
### Traits
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of (A) Sleep Breath or
(B) Spellcasting to cast Scorching Ray.
**Rend.** Melee Attack Roll: +11, reach 10 ft. Hit: 17 (2d10 + 6) Slashing damage plus 4 (1d8) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 18, each creature in a 60-foot-long, 5-footwide Line. Failure: 45 (10d8) Fire damage. Success: Half damage.
**Sleep Breath.** Constitution Saving Throw: DC 18, each creature in a 60-foot Cone. Failure: The target has the Incapacitated condition until the end of its next turn, at which point it repeats the save. Second Failure: The target has the Unconscious condition for 10 minutes. This effect ends for the target if it takes damage or a creature within 5 feet of it takes an action to wake it.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 16):
**At Will:** Detect Magic, Minor Illusion, Scorching Ray, Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell), Speak with Animals
**1/Day Each:** Detect Thoughts, Control Weather

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Blazing Light.** The dragon uses Spellcasting to cast Scorching Ray.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.
**Scorching Sands.** Dexterity Saving Throw: DC 16, one creature the dragon can see within 120 feet. Failure: 27 (6d8) Fire damage, and the target’s Speed is halved until the end of its next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 10, mod: 0, save: 5}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 13, mod: 1, save: 6}
  cha: {score: 17, mod: 3, save: 3}
ac: 18
initiative: 10
hp: 172
max_hp: 172
hp_dice: 15d12+75
speed: 40 ft., Burrow 30 ft., Fly 80 ft.
skills: History +7, Perception +11, Persuasion +8, Stealth +5
immunities: Fire
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 21
languages: Common, Draconic
cr: 13
xp: 10000
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 11
  damage:
  - {dice: 2d10+6, type: slashing}
  - {dice: 1d8, type: fire}
  reach: 10
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 18
  damage:
  - {dice: 10d8, type: fire}
  half_on_save: true
- name: Sleep Breath
  ability: con
  dc: 18
  damage: []
  half_on_save: false
- name: Scorching Sands
  ability: dex
  dc: 16
  damage:
  - {dice: 6d8, type: fire}
  half_on_save: false
kind: Huge Dragon (Metallic), Chaotic Good
```
