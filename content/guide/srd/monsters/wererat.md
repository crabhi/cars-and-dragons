---
title: Wererat
type: monster
summary: 'Medium or Small Monstrosity (Lycanthrope), Lawful Evil. CR 2, AC 13, HP 60. Attacks: Bite (Rat or Hybrid Form Only) +5, Scratch +5.'
---
### Actions
**Multiattack.** The wererat makes two attacks, using Scratch or Hand Crossbow in any combination. It can replace one attack with a Bite attack.
**Bite (Rat or Hybrid Form Only).** Melee Attack Roll: +5, reach 5 ft. Hit: 8 (2d4 + 3) Piercing damage. If the target is a Humanoid, it is subjected to the following effect. Constitution Saving Throw: DC 11. Failure: The target is cursed. If the cursed target drops to 0 Hit Points, it instead becomes a Wererat under the GM’s control and has 10 Hit Points. Success: The target is immune to this wererat’s curse for 24 hours.
**Scratch.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Slashing damage.
Hand Crossbow (Humanoid or Hybrid Form Only). Ranged Attack Roll: +5, range 30/120 ft. Hit: 6 (1d6 + 3) Piercing damage.

### Bonus Actions
**Shape-Shift.** The wererat shape-shifts into a Medium rat-humanoid hybrid or a Small rat, or it returns to its true humanoid form. Its game statistics, other than its size, are the same in each form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 3
hp: 60
max_hp: 60
hp_dice: 11d8+11
speed: 30 ft., Climb 30 ft.
skills: Perception +4, Stealth +5
gear: Hand Crossbow
senses: Darkvision 60 ft.; Passive Perception 14
languages: Common (can’t speak in rat form)
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite (Rat or Hybrid Form Only)
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d4+3, type: piercing}
  reach: 5
- name: Scratch
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: piercing}
  reach: 5
  range: [30, 120]
kind: Medium or Small Monstrosity (Lycanthrope), Lawful Evil
```
