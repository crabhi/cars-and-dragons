---
title: Adult Copper Dragon
type: monster
summary: 'Huge Dragon (Metallic), Chaotic Good. CR 14, AC 18, HP 184. Attacks: Rend +11.'
---
### Traits
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of (A) Slowing Breath or (B) Spellcasting to cast Mind Spike (level 4 version).
**Rend.** Melee Attack Roll: +11, reach 10 ft. Hit: 17 (2d10 + 6) Slashing damage plus 4 (1d8) Acid damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 18, each creature in an 60-foot-long, 5-footwide Line. Failure: 54 (12d8) Acid damage. Success: Half damage.
**Slowing Breath.** Constitution Saving Throw: DC 18, each creature in a 60-foot Cone. Failure: The target can’t take Reactions; its Speed is halved; and it can take either an action or a Bonus Action on its turn, not both. This effect lasts until the end of its next turn.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 17):
**At Will:** Detect Magic, Mind Spike (level 4 version), Minor Illusion, Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell)
**1/Day Each:** Greater Restoration, Major Image

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Giggling Magic.** Charisma Saving Throw: DC 17, one creature the dragon can see within 90 feet. Failure: 24 (7d6) Psychic damage. Until the end of its next turn, the target rolls 1d6 whenever it makes an ability check or attack roll and subtracts the number rolled from the D20 Test. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Mind Jolt.** The dragon uses Spellcasting to cast Mind Spike (level 4 version). The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 12, mod: 1, save: 6}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 15, mod: 2, save: 7}
  cha: {score: 18, mod: 4, save: 4}
ac: 18
initiative: 11
hp: 184
max_hp: 184
hp_dice: 16d12+80
speed: 40 ft., Climb 40 ft., Fly 80 ft.
skills: Deception +9, Perception +12, Stealth +6
immunities: Acid
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 22
languages: Common, Draconic
cr: 14
xp: 11500
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 11
  damage:
  - {dice: 2d10+6, type: slashing}
  - {dice: 1d8, type: acid}
  reach: 10
save_actions:
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 18
  damage:
  - {dice: 12d8, type: acid}
  half_on_save: true
- name: Slowing Breath
  ability: con
  dc: 18
  damage: []
  half_on_save: false
- name: Giggling Magic
  ability: cha
  dc: 17
  damage:
  - {dice: 7d6, type: psychic}
  half_on_save: false
kind: Huge Dragon (Metallic), Chaotic Good
```
