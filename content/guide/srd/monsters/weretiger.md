---
title: Weretiger
type: monster
summary: 'Medium or Small Monstrosity (Lycanthrope), Neutral. CR 4, AC 12, HP 120. Attacks: Bite (Tiger or Hybrid Form Only) +5, Scratch +5, Longbow (Humanoid or Hybrid Form Only) +4.'
---
### Actions
**Multiattack.** The weretiger makes two attacks, using Scratch or Longbow in any combination. It can replace one attack with a Bite attack.
**Bite (Tiger or Hybrid Form Only).** Melee Attack Roll: +5, reach 5 ft. Hit: 12 (2d8 + 3) Piercing damage. If the target is a Humanoid, it is subjected to the following effect. Constitution Saving Throw: DC 13. Failure: The target is cursed. If the cursed target drops to 0 Hit Points, it instead becomes a Weretiger under the GM’s control and has 10 Hit Points. Success: The target is immune to this weretiger’s curse for 24 hours.
**Scratch.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage.
**Longbow (Humanoid or Hybrid Form Only).** Ranged Attack Roll: +4, range 150/600 ft. Hit: 11 (2d8 + 2) Piercing damage.

### Bonus Actions
**Prowl (Tiger or Hybrid Form Only).** The weretiger moves up to its Speed without provoking Opportunity Attacks. At the end of this movement, the weretiger can take the Hide action.
**Shape-Shift.** The weretiger shape-shifts into a Large tiger-humanoid hybrid or a Large tiger, or it returns to its true humanoid form. Its game statistics, other than its size, are the same in each form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 11, mod: 0, save: 0}
ac: 12
initiative: 2
hp: 120
max_hp: 120
hp_dice: 16d8+48
speed: 30 ft., 40 ft. (tiger form only)
skills: Perception +5, Stealth +4
gear: Longbow
senses: Darkvision 60 ft.; Passive Perception 15
languages: Common (can’t speak in tiger form)
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Bite (Tiger or Hybrid Form Only)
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
kind: Medium or Small Monstrosity (Lycanthrope), Neutral
```
