---
title: Ancient Copper Dragon
type: monster
summary: 'Gargantuan Dragon (Metallic), Chaotic Good. CR 21, AC 21, HP 367. Attacks: Rend +15.'
---
### Traits
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of (A) Slowing Breath or (B) Spellcasting to cast Mind Spike (level 5 version).
**Rend.** Melee Attack Roll: +15, reach 15 ft. Hit: 19 (2d10 + 8) Slashing damage plus 9 (2d8) Acid damage.
**Acid Breath (Recharge 5–6).** Dexterity Saving Throw: DC 22, each creature in an 90-foot-long, 10-footwide Line. Failure: 63 (14d8) Acid damage. Success: Half damage.
**Slowing Breath.** Constitution Saving Throw: DC 22, each creature in a 90-foot Cone. Failure: The target can’t take Reactions; its Speed is halved; and it can take either an action or a Bonus Action on its turn, not both. This effect lasts until the end of its next turn.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 21):
**At Will:** Detect Magic, Mind Spike (level 5 version), Minor Illusion, Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell)
**1/Day Each:** Greater Restoration, Major Image, Project Image

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Giggling Magic.** Charisma Saving Throw: DC 21, one creature the dragon can see within 120 feet. Failure: 31 (9d6) Psychic damage. Until the end of its next turn, the target rolls 1d8 whenever it makes an ability check or attack roll and subtracts the number rolled from the D20 Test. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Mind Jolt.** The dragon uses Spellcasting to cast Mind Spike (level 5 version). The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 27, mod: 8, save: 8}
  dex: {score: 12, mod: 1, save: 8}
  con: {score: 25, mod: 7, save: 7}
  int: {score: 20, mod: 5, save: 5}
  wis: {score: 17, mod: 3, save: 10}
  cha: {score: 22, mod: 6, save: 6}
ac: 21
initiative: 15
hp: 367
max_hp: 367
hp_dice: 21d20+147
speed: 40 ft., Climb 40 ft., Fly 80 ft.
skills: Deception +13, Perception +17, Stealth +8
immunities: Acid
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 27
languages: Common, Draconic
cr: 21
xp: 33000
proficiency: 7
attacks:
- name: Rend
  kind: melee
  bonus: 15
  damage:
  - {dice: 2d10+8, type: slashing}
  - {dice: 2d8, type: acid}
  reach: 15
save_actions:
- name: Acid Breath (Recharge 5–6)
  ability: dex
  dc: 22
  damage:
  - {dice: 14d8, type: acid}
  half_on_save: true
- name: Slowing Breath
  ability: con
  dc: 22
  damage: []
  half_on_save: false
- name: Giggling Magic
  ability: cha
  dc: 21
  damage:
  - {dice: 9d6, type: psychic}
  half_on_save: false
kind: Gargantuan Dragon (Metallic), Chaotic Good
```
