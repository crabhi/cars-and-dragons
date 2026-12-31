---
title: Adult Bronze Dragon
type: monster
summary: 'Huge Dragon (Metallic), Lawful Good. CR 15, AC 18, HP 212. Attacks: Rend +12.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of (A) Repulsion Breath or (B) Spellcasting to cast Guiding Bolt (level 2 version).
**Rend.** Melee Attack Roll: +12, reach 10 ft. Hit: 16 (2d8 + 7) Slashing damage plus 5 (1d10) Lightning damage.
**Lightning Breath (Recharge 5–6).** Dexterity Saving Throw: DC 19, each creature in a 90-foot-long, 5-footwide Line. Failure: 55 (10d10) Lightning damage. Success: Half damage.
**Repulsion Breath.** Strength Saving Throw: DC 19, each creature in a 30-foot Cone. Failure: The target is pushed up to 60 feet straight away from the dragon and has the Prone condition.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 17, +10 to hit with spell attacks):
**At Will:** Detect Magic, Guiding Bolt (level 2 version), Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell), Speak with Animals, Thaumaturgy
**1/Day Each:** Detect Thoughts, Water Breathing

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Guiding Light.** The dragon uses Spellcasting to cast Guiding Bolt (level 2 version).
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.
**Thunderclap.** Constitution Saving Throw: DC 17, each creature in a 20-foot-radius Sphere centered on a point the dragon can see within 90 feet. Failure: 10 (3d6) Thunder damage, and the target has the Deafened condition until the end of its next turn.

```yaml stats
abilities:
  str: {score: 25, mod: 7, save: 7}
  dex: {score: 10, mod: 0, save: 5}
  con: {score: 23, mod: 6, save: 6}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 7}
  cha: {score: 20, mod: 5, save: 5}
ac: 18
initiative: 10
hp: 212
max_hp: 212
hp_dice: 17d12+102
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Insight +7, Perception +12, Stealth +5
immunities: Lightning
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 22
languages: Common, Draconic
cr: 15
xp: 13000
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 12
  damage:
  - {dice: 2d8+7, type: slashing}
  - {dice: 1d10, type: lightning}
  reach: 10
save_actions:
- name: Lightning Breath (Recharge 5–6)
  ability: dex
  dc: 19
  damage:
  - {dice: 10d10, type: lightning}
  half_on_save: true
- name: Repulsion Breath
  ability: str
  dc: 19
  damage: []
  half_on_save: false
- name: Thunderclap
  ability: con
  dc: 17
  damage:
  - {dice: 3d6, type: thunder}
  half_on_save: false
kind: Huge Dragon (Metallic), Lawful Good
```
