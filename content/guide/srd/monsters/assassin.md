---
title: Assassin
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 8, AC 16, HP 97. Attacks: Shortsword +7, Light Crossbow +7.'
---
### Traits
**Evasion.** If the assassin is subjected to an effect that allows it to make a Dexterity saving throw to take only half damage, the assassin instead takes no damage if it succeeds on the save and only half damage if it fails. It can’t use this trait if it has the Incapacitated condition.

### Actions
**Multiattack.** The assassin makes three attacks, using Shortsword or Light Crossbow in any combination.
**Shortsword.** Melee Attack Roll: +7, reach 5 ft. Hit: 7 (1d6 + 4) Piercing damage plus 17 (5d6) Poison damage, and the target has the Poisoned condition until the start of the assassin’s next turn.
**Light Crossbow.** Ranged Attack Roll: +7, range 80/320 ft. Hit: 8 (1d8 + 4) Piercing damage plus 21 (6d6) Poison damage.

### Bonus Actions
**Cunning Action.** The assassin takes the Dash, Disengage, or Hide action.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 18, mod: 4, save: 7}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 16, mod: 3, save: 6}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 16
initiative: 10
hp: 97
max_hp: 97
hp_dice: 15d8+30
speed: 30 ft.
skills: Acrobatics +7, Perception +6, Stealth +10
resistances: Poison
gear: Light Crossbow, Shortsword, Studded Leather Armor
senses: Passive Perception 16
languages: Common, Thieves’ Cant
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Shortsword
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d6+4, type: piercing}
  - {dice: 5d6, type: poison}
  reach: 5
- name: Light Crossbow
  kind: ranged
  bonus: 7
  damage:
  - {dice: 1d8+4, type: piercing}
  - {dice: 6d6, type: poison}
  range: [80, 320]
kind: Medium or Small Humanoid, Neutral
```
