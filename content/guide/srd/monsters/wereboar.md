---
title: Wereboar
type: monster
summary: 'Medium or Small Monstrosity (Lycanthrope), Neutral Evil. CR 4, AC 15, HP 97. Attacks: Gore (Boar or Hybrid Form Only) +5, Javelin (Humanoid or Hybrid Form Only) +5, Tusk (Boar or Hybrid Form Only) +5.'
---
### Actions
**Multiattack.** The wereboar makes two attacks, using Javelin or Tusk in any combination. It can replace one attack with a Gore attack.
**Gore (Boar or Hybrid Form Only).** Melee Attack Roll: +5, reach 5 ft. Hit: 12 (2d8 + 3) Piercing damage. If the target is a Humanoid, it is subjected to the following effect. Constitution Saving Throw: DC 12. Failure: The target is cursed. If the cursed target drops to 0 Hit Points, it instead becomes a Wereboar under the GM’s control and has 10 Hit Points. Success: The target is immune to this wereboar’s curse for 24 hours.
**Javelin (Humanoid or Hybrid Form Only).** Melee or Ranged Attack Roll: +5, reach 5 ft. or range 30/120 ft. Hit: 13 (3d6 + 3) Piercing damage.
**Tusk (Boar or Hybrid Form Only).** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Piercing damage. If the target is a Medium or smaller creature and the wereboar moved 20+ feet straight toward it immediately before the hit, the target takes an extra 7 (2d6) Piercing damage and has the Prone condition.

### Bonus Actions
**Shape-Shift.** The wereboar shape-shifts into a Medium boar-humanoid hybrid or a Small boar, or it returns to its true humanoid form. Its game statistics, other than its size, are the same in each form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 8, mod: -1, save: -1}
ac: 15
initiative: 2
hp: 97
max_hp: 97
hp_dice: 15d8+30
speed: 30 ft., 40 ft. (boar form only)
skills: Perception +2
gear: Javelins (6)
senses: Passive Perception 12
languages: Common (can’t speak in boar form)
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Gore (Boar or Hybrid Form Only)
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d8+3, type: piercing}
  reach: 5
- name: Javelin (Humanoid or Hybrid Form Only)
  kind: melee or ranged
  bonus: 5
  damage:
  - {dice: 3d6+3, type: piercing}
  reach: 5
  range: [30, 120]
- name: Tusk (Boar or Hybrid Form Only)
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: piercing}
  - {dice: 2d6, type: piercing}
  reach: 5
kind: Medium or Small Monstrosity (Lycanthrope), Neutral Evil
```
