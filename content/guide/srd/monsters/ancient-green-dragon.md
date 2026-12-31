---
title: Ancient Green Dragon
type: monster
summary: 'Gargantuan Dragon (Chromatic), Lawful Evil. CR 22, AC 21, HP 402. Attacks: Rend +15.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Spellcasting to cast Mind Spike (level 5 version).
**Rend.** Melee Attack Roll: +15, reach 15 ft. Hit: 17 (2d8 + 8) Slashing damage plus 10 (3d6) Poison damage.
**Poison Breath (Recharge 5–6).** Constitution Saving Throw: DC 22, each creature in a 90-foot Cone. Failure: 77 (22d6) Poison damage. Success: Half damage.
**Spellcasting.** The dragon casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 21):
**At Will:** Detect Magic, Mind Spike (level 5 version)
**1/Day Each:** Geas, Modify Memory

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Mind Invasion.** The dragon uses Spellcasting to cast Mind Spike (level 5 version).
**Noxious Miasma.** Constitution Saving Throw: DC 21, each creature in a 30-foot-radius Sphere centered on a point the dragon can see within 90 feet. Failure: 17 (5d6) Poison damage, and the target takes a −2 penalty to AC until the end of its next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.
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
hp: 402
max_hp: 402
hp_dice: 23d20+161
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Deception +13, Perception +17, Persuasion +13, Stealth +8
immunities: Poison; Poisoned
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 27
languages: Common, Draconic
cr: 22
xp: 41000
proficiency: 7
attacks:
- name: Rend
  kind: melee
  bonus: 15
  damage:
  - {dice: 2d8+8, type: slashing}
  - {dice: 3d6, type: poison}
  reach: 15
save_actions:
- name: Poison Breath (Recharge 5–6)
  ability: con
  dc: 22
  damage:
  - {dice: 22d6, type: poison}
  half_on_save: true
- name: Noxious Miasma
  ability: con
  dc: 21
  damage:
  - {dice: 5d6, type: poison}
  half_on_save: false
kind: Gargantuan Dragon (Chromatic), Lawful Evil
```
