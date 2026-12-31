---
title: Chain Devil
type: monster
summary: 'Medium Fiend (Devil), Lawful Evil. CR 8, AC 15, HP 85. Attacks: Chain +7.'
---
### Traits
**Diabolical Restoration.** If the devil dies outside the Nine Hells, its body disappears in sulfurous smoke, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.
**Magic Resistance.** The devil has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The devil makes two Chain attacks and uses Conjure Infernal Chain.
**Chain.** Melee Attack Roll: +7, reach 10 ft. Hit: 11 (2d6 + 4) Slashing damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 14) from one of two chains, and it has the Restrained condition until the grapple ends.
**Conjure Infernal Chain.** The devil conjures a fiery chain to bind a creature. Dexterity Saving Throw: DC 15, one creature the devil can see within 60 feet. Failure: 9 (2d4 + 4) Fire damage, and the target has the Restrained condition until the end of the devil’s next turn, at which point the chain disappears. If the target is Large or smaller, the devil moves the target up to 30 feet straight toward itself. Success: The chain disappears.

### Reactions
**Unnerving Gaze.** Trigger: A creature the devil can see starts its turn within 30 feet of the devil and can see the devil. Response—Wisdom Saving Throw: DC 15, the triggering creature. Failure: The target has the Frightened condition until the end of its turn. Success: The target is immune to this devil’s Unnerving Gaze for 24 hours.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 18, mod: 4, save: 7}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 4}
  cha: {score: 14, mod: 2, save: 2}
ac: 15
initiative: 5
hp: 85
max_hp: 85
hp_dice: 10d8+40
speed: 30 ft.
resistances: Bludgeoning, Cold, Piercing, Slashing
immunities: Fire, Poison; Poisoned
senses: Darkvision 120 ft. (unimpeded by magical Darkness); Passive Perception 11
languages: Infernal; telepathy 120 ft.
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Chain
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: slashing}
  reach: 10
kind: Medium Fiend (Devil), Lawful Evil
```
