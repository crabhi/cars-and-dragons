---
title: Pit Fiend
type: monster
summary: 'Large Fiend (Devil), Lawful Evil. CR 20, AC 21, HP 337. Attacks: Bite +14, Devilish Claw +14, Fiery Mace +14.'
---
### Traits
**Diabolical Restoration.** If the pit fiend dies outside the Nine Hells, its body disappears in sulfurous smoke, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.
**Fear Aura.** The pit fiend emanates an aura in a 20foot Emanation while it doesn’t have the Incapacitated condition. Wisdom Saving Throw: DC 21, any enemy that starts its turn in the aura. Failure: The target has the Frightened condition until the start of its next turn. Success: The target is immune to this pit fiend’s aura for 24 hours.
**Legendary Resistance (4/Day).** If the pit fiend fails a saving throw, it can choose to succeed instead.
**Magic Resistance.** The pit fiend has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The pit fiend makes one Bite attack, two Devilish Claw attacks, and one Fiery Mace attack.
**Bite.** Melee Attack Roll: +14, reach 10 ft. Hit: 18 (3d6 + 8) Piercing damage. If the target is a creature, it must make the following saving throw. Constitution Saving Throw: DC 21. Failure: The target has the Poisoned condition. While Poisoned, the target can’t regain Hit Points and takes 21 (6d6) Poison damage at the start of each of its turns, and it repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.
**Devilish Claw.** Melee Attack Roll: +14, reach 10 ft. Hit: 26 (4d8 + 8) Necrotic damage.
**Fiery Mace.** Melee Attack Roll: +14, reach 10 ft. Hit: 22 (4d6 + 8) Force damage plus 21 (6d6) Fire damage.
**Hellfire Spellcasting (Recharge 4–6).** The pit fiend casts Fireball (level 5 version) twice, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 21). It can replace one Fireball with Hold Monster (level 7 version) or Wall of Fire.

```yaml stats
abilities:
  str: {score: 26, mod: 8, save: 8}
  dex: {score: 14, mod: 2, save: 8}
  con: {score: 24, mod: 7, save: 7}
  int: {score: 22, mod: 6, save: 6}
  wis: {score: 18, mod: 4, save: 10}
  cha: {score: 24, mod: 7, save: 7}
ac: 21
initiative: 14
hp: 337
max_hp: 337
hp_dice: 27d10+189
speed: 30 ft., Fly 60 ft.
skills: Perception +10, Persuasion +19
resistances: Cold
immunities: Fire, Poison; Poisoned
senses: Truesight 120 ft.; Passive Perception 20
languages: Infernal; telepathy 120 ft.
cr: 20
xp: 25000
proficiency: 6
attacks:
- name: Bite
  kind: melee
  bonus: 14
  damage:
  - {dice: 3d6+8, type: piercing}
  - {dice: 6d6, type: poison}
  reach: 10
- name: Devilish Claw
  kind: melee
  bonus: 14
  damage:
  - {dice: 4d8+8, type: necrotic}
  reach: 10
- name: Fiery Mace
  kind: melee
  bonus: 14
  damage:
  - {dice: 4d6+8, type: force}
  - {dice: 6d6, type: fire}
  reach: 10
kind: Large Fiend (Devil), Lawful Evil
```
