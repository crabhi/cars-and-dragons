---
title: Glabrezu
type: monster
summary: 'Large Fiend (Demon), Chaotic Evil. CR 9, AC 17, HP 189. Attacks: Pincer +9.'
---
### Traits
**Demonic Restoration.** If the glabrezu dies outside the Abyss, its body dissolves into ichor, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Abyss.
**Magic Resistance.** The glabrezu has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The glabrezu makes two Pincer attacks and uses Pummel or Spellcasting.
**Pincer.** Melee Attack Roll: +9, reach 10 ft. Hit: 16 (2d10 + 5) Slashing damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 15) from one of two pincers.
**Pummel.** Dexterity Saving Throw: DC 17, one creature Grappled by the glabrezu. Failure: 15 (3d6 + 5) Bludgeoning damage. Success: Half damage.
**Spellcasting.** The glabrezu casts one of the following spells, requiring no Material components and using Intelligence as the spellcasting ability (spell save DC 16):
**At Will:** Darkness, Detect Magic, Dispel Magic
**1/Day Each:** Confusion, Fly, Power Word Stun

```yaml stats
abilities:
  str: {score: 20, mod: 5, save: 9}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 21, mod: 5, save: 9}
  int: {score: 19, mod: 4, save: 4}
  wis: {score: 17, mod: 3, save: 7}
  cha: {score: 16, mod: 3, save: 7}
ac: 17
initiative: 6
hp: 189
max_hp: 189
hp_dice: 18d10+90
speed: 40 ft.
skills: Deception +7, Perception +7
resistances: Cold, Fire, Lightning
immunities: Poison; Poisoned
senses: Truesight 120 ft.; Passive Perception 17
languages: Abyssal; telepathy 120 ft.
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Pincer
  kind: melee
  bonus: 9
  damage:
  - {dice: 2d10+5, type: slashing}
  reach: 10
save_actions:
- name: Pummel
  ability: dex
  dc: 17
  damage:
  - {dice: 3d6+5, type: bludgeoning}
  half_on_save: true
kind: Large Fiend (Demon), Chaotic Evil
```
