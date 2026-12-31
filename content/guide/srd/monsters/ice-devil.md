---
title: Ice Devil
type: monster
summary: 'Large Fiend (Devil), Lawful Evil. CR 14, AC 18, HP 228. Attacks: Ice Spear +10, Tail +10.'
---
### Traits
**Diabolical Restoration.** If the devil dies outside the
Nine Hells, its body disappears in sulfurous smoke, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.
**Magic Resistance.** The devil has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The devil makes three Ice Spear attacks. It can replace one attack with a Tail attack.
**Ice Spear.** Melee or Ranged Attack Roll: +10, reach 5 ft. or range 30/120 ft. Hit: 14 (2d8 + 5) Piercing damage plus 10 (3d6) Cold damage. Until the end of its next turn, the target can’t take a Bonus Action or Reaction, its Speed decreases by 10 feet, and it can move or take one action on its turn, not both. Hit or Miss: The spear magically returns to the devil’s hand immediately after a ranged attack.
**Tail.** Melee Attack Roll: +10, reach 10 ft. Hit: 15 (3d6 + 5) Bludgeoning damage plus 18 (4d8) Cold damage.
**Ice Wall (Recharge 6).** The devil casts Wall of Ice (level 8 version), requiring no spell components and using Intelligence as the spellcasting ability (spell save DC 17).

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 14, mod: 2, save: 7}
  con: {score: 18, mod: 4, save: 9}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 15, mod: 2, save: 7}
  cha: {score: 18, mod: 4, save: 9}
ac: 18
initiative: 7
hp: 228
max_hp: 228
hp_dice: 24d10+96
speed: 40 ft.
skills: Insight +7, Perception +7, Persuasion +9
immunities: Cold, Fire, Poison; Poisoned
senses: Blindsight 120 ft.; Passive Perception 17
languages: Infernal; telepathy 120 ft.
cr: 14
xp: 11500
proficiency: 5
attacks:
- name: Ice Spear
  kind: melee or ranged
  bonus: 10
  damage:
  - {dice: 2d8+5, type: piercing}
  - {dice: 3d6, type: cold}
  reach: 5
  range: [30, 120]
- name: Tail
  kind: melee
  bonus: 10
  damage:
  - {dice: 3d6+5, type: bludgeoning}
  - {dice: 4d8, type: cold}
  reach: 10
kind: Large Fiend (Devil), Lawful Evil
```
