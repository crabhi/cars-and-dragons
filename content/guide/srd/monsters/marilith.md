---
title: Marilith
type: monster
summary: 'Large Fiend (Demon), Chaotic Evil. CR 16, AC 16, HP 220. Attacks: Pact Blade +10.'
---
### Traits
**Demonic Restoration.** If the marilith dies outside the Abyss, its body dissolves into ichor, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Abyss.
**Magic Resistance.** The marilith has Advantage on saving throws against spells and other magical effects.
**Reactive.** The marilith can take one Reaction on every turn of combat.

### Actions
**Multiattack.** The marilith makes six Pact Blade attacks and uses Constrict.
**Pact Blade.** Melee Attack Roll: +10, reach 5 ft. Hit: 10 (1d10 + 5) Slashing damage plus 7 (2d6) Necrotic damage.
**Constrict.** Strength Saving Throw: DC 17, one Medium or smaller creature the marilith can see within 5 feet. Failure: 15 (2d10 + 4) Bludgeoning damage. The target has the Grappled condition (escape DC 14), and it has the Restrained condition until the grapple ends.

### Bonus Actions
**Teleport (Recharge 5–6).** The marilith teleports up to 120 feet to an unoccupied space it can see.

### Reactions
**Parry.** Trigger: The marilith is hit by a melee attack roll while holding a weapon. Response: The marilith adds 5 to its AC against that attack, possibly causing it to miss.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 9}
  dex: {score: 20, mod: 5, save: 5}
  con: {score: 20, mod: 5, save: 10}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 16, mod: 3, save: 8}
  cha: {score: 20, mod: 5, save: 10}
ac: 16
initiative: 10
hp: 220
max_hp: 220
hp_dice: 21d10+105
speed: 40 ft., Climb 40 ft.
skills: Perception +8
resistances: Cold, Fire, Lightning
immunities: Poison; Poisoned
senses: Truesight 120 ft.; Passive Perception 18
languages: Abyssal; telepathy 120 ft.
cr: 16
xp: 15000
proficiency: 5
attacks:
- name: Pact Blade
  kind: melee
  bonus: 10
  damage:
  - {dice: 1d10+5, type: slashing}
  - {dice: 2d6, type: necrotic}
  reach: 5
save_actions:
- name: Constrict
  ability: str
  dc: 17
  damage:
  - {dice: 2d10+4, type: bludgeoning}
  half_on_save: false
kind: Large Fiend (Demon), Chaotic Evil
```
