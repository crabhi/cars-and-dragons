---
title: Adult Gold Dragon
type: monster
summary: 'Huge Dragon (Metallic), Lawful Good. CR 17, AC 19, HP 243. Attacks: Rend +14.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of (A) Spellcasting to cast Guiding Bolt (level 2 version) or (B) Weakening Breath.
**Rend.** Melee Attack Roll: +14, reach 10 ft. Hit: 17 (2d8 + 8) Slashing damage plus 4 (1d8) Fire damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 21, each creature in a 60-foot Cone. Failure: 66 (12d10) Fire damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 21, +13 to hit with spell attacks):
**At Will:** Detect Magic, Guiding Bolt (level 2 version), Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell)
**1/Day Each:** Flame Strike, Zone of Truth
**Weakening Breath.** Strength Saving Throw: DC 21, each creature that isn’t currently affected by this breath in a 60-foot Cone. Failure: The target has Disadvantage on Strength-based D20 Tests and subtracts 3 (1d6) from its damage rolls. It repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Banish.** Charisma Saving Throw: DC 21, one creature the dragon can see within 120 feet. Failure: 10 (3d6) Force damage, and the target has the Incapacitated condition and is transported to a harmless demiplane until the start of the dragon’s next turn, at which point it reappears in an unoccupied space of the dragon’s choice within 120 feet of the dragon. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Guiding Light.** The dragon uses Spellcasting to cast Guiding Bolt (level 2 version).
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 27, mod: 8, save: 8}
  dex: {score: 14, mod: 2, save: 8}
  con: {score: 25, mod: 7, save: 7}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 8}
  cha: {score: 24, mod: 7, save: 7}
ac: 19
initiative: 14
hp: 243
max_hp: 243
hp_dice: 18d12+126
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Insight +8, Perception +14, Persuasion +13, Stealth +8
immunities: Fire
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 24
languages: Common, Draconic
cr: 17
xp: 18000
proficiency: 6
attacks:
- name: Rend
  kind: melee
  bonus: 14
  damage:
  - {dice: 2d8+8, type: slashing}
  - {dice: 1d8, type: fire}
  reach: 10
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 21
  damage:
  - {dice: 12d10, type: fire}
  half_on_save: true
- name: Weakening Breath
  ability: str
  dc: 21
  damage: []
  half_on_save: false
- name: Banish
  ability: cha
  dc: 21
  damage:
  - {dice: 3d6, type: force}
  half_on_save: false
kind: Huge Dragon (Metallic), Lawful Good
```
