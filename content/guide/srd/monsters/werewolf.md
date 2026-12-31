---
title: Werewolf
type: monster
summary: 'Medium or Small Monstrosity (Lycanthrope), Chaotic Evil. CR 3, AC 15, HP 71. Attacks: Bite (Wolf or Hybrid Form Only) +5, Scratch +5, Longbow (Humanoid or Hybrid Form Only) +4.'
---
### Traits
**Pack Tactics.** The werewolf has Advantage on an attack roll against a creature if at least one of the werewolf’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.

### Actions
**Multiattack.** The werewolf makes two attacks, using Scratch or Longbow in any combination. It can replace one attack with a Bite attack.
**Bite (Wolf or Hybrid Form Only).** Melee Attack Roll: +5, reach 5 ft. Hit: 12 (2d8 + 3) Piercing damage. If the target is a Humanoid, it is subjected to the following effect. Constitution Saving Throw: DC 12. Failure: The target is cursed. If the cursed target drops to 0 Hit Points, it instead becomes a Werewolf under the GM’s control and has 10 Hit Points. Success: The target is immune to this werewolf’s curse for 24 hours.
**Scratch.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage.
**Longbow (Humanoid or Hybrid Form Only).** Ranged Attack Roll: +4, range 150/600 ft. Hit: 11 (2d8 + 2) Piercing damage.

### Bonus Actions
**Shape-Shift.** The werewolf shape-shifts into a Large wolf-humanoid hybrid or a Medium wolf, or it returns to its true humanoid form. Its game statistics, other than its size, are the same in each form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 15
initiative: 4
hp: 71
max_hp: 71
hp_dice: 11d8+22
speed: 30 ft., 40 ft. (wolf form only)
skills: Perception +4, Stealth +4
gear: Longbow
senses: Darkvision 60 ft.; Passive Perception 14
languages: Common (can’t speak in wolf form)
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Bite (Wolf or Hybrid Form Only)
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d8+3, type: piercing}
  reach: 5
- name: Scratch
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: slashing}
  reach: 5
- name: Longbow (Humanoid or Hybrid Form Only)
  kind: ranged
  bonus: 4
  damage:
  - {dice: 2d8+2, type: piercing}
  range: [150, 600]
kind: Medium or Small Monstrosity (Lycanthrope), Chaotic Evil
```
