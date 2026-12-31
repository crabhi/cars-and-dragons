---
title: Gnoll Warrior
type: monster
summary: 'Medium Fiend, Chaotic Evil. CR 1/2, AC 15, HP 27. Attacks: Rend +4, Bone Bow +3.'
---
### Actions
**Rend.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage.
**Bone Bow.** Ranged Attack Roll: +3, range 150/600 ft. Hit: 6 (1d10 + 1) Piercing damage.

### Bonus Actions
**Rampage (1/Day).** Immediately after dealing damage to a creature that is already Bloodied, the gnoll moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 7, mod: -2, save: -2}
ac: 15
initiative: 1
hp: 27
max_hp: 27
hp_dice: 6d8
speed: 30 ft.
senses: Darkvision 60 ft.; Passive Perception 10
languages: Gnoll
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  reach: 5
- name: Bone Bow
  kind: ranged
  bonus: 3
  damage:
  - {dice: 1d10+1, type: piercing}
  range: [150, 600]
kind: Medium Fiend, Chaotic Evil
```
