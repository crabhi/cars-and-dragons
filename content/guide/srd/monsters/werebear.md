---
title: Werebear
type: monster
summary: 'Medium or Small Monstrosity (Lycanthrope), Neutral Good. CR 5, AC 15, HP 135. Attacks: Bite (Bear or Hybrid Form Only) +7, Handaxe (Humanoid or Hybrid Form Only) +7, Rend (Bear or Hybrid Form Only) +7.'
---
### Actions
**Multiattack.** The werebear makes two attacks, using Handaxe or Rend in any combination. It can replace one attack with a Bite attack.
**Bite (Bear or Hybrid Form Only).** Melee Attack Roll: +7, reach 5 ft. Hit: 17 (2d12 + 4) Piercing damage. If the target is a Humanoid, it is subjected to the following effect. Constitution Saving Throw: DC 14. Failure: The target is cursed. If the cursed target drops to 0 Hit Points, it instead becomes a Werebear under the GM’s control and has 10 Hit Points. Success: The target is immune to this werebear’s curse for 24 hours.
**Handaxe (Humanoid or Hybrid Form Only).** Melee or Ranged Attack Roll: +7, reach 5 ft or range 20/60 ft. Hit: 14 (3d6 + 4) Slashing damage.
**Rend (Bear or Hybrid Form Only).** Melee Attack Roll: +7, reach 5 ft. Hit: 13 (2d8 + 4) Slashing damage.

### Bonus Actions
**Shape-Shift.** The werebear shape-shifts into a Large bear-humanoid hybrid form or a Large bear, or it returns to its true humanoid form. Its game statistics, other than its size, are the same in each form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 17, mod: 3, save: 3}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 12, mod: 1, save: 1}
ac: 15
initiative: 3
hp: 135
max_hp: 135
hp_dice: 18d8+54
speed: 30 ft., 40 ft. (bear form only), Climb 30 ft. (bear form only)
skills: Perception +7
gear: Handaxes (4)
senses: Darkvision 60 ft.; Passive Perception 17
languages: Common (can’t speak in bear form)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Bite (Bear or Hybrid Form Only)
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d12+4, type: piercing}
  reach: 5
- name: Handaxe (Humanoid or Hybrid Form Only)
  kind: melee or ranged
  bonus: 7
  damage:
  - {dice: 3d6+4, type: slashing}
  reach: 5
  range: [20, 60]
- name: Rend (Bear or Hybrid Form Only)
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+4, type: slashing}
  reach: 5
kind: Medium or Small Monstrosity (Lycanthrope), Neutral Good
```
