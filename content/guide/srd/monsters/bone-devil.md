---
title: Bone Devil
type: monster
summary: 'Large Fiend (Devil), Lawful Evil. CR 9, AC 16, HP 161. Attacks: Claw +8, Infernal Sting +8.'
---
### Traits
**Diabolical Restoration.** If the devil dies outside the Nine Hells, its body disappears in sulfurous smoke, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.
**Magic Resistance.** The devil has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The devil makes two Claw attacks and one Infernal Sting attack.
**Claw.** Melee Attack Roll: +8, reach 10 ft. Hit: 13 (2d8 + 4) Slashing damage.
**Infernal Sting.** Melee Attack Roll: +8, reach 10 ft. Hit: 15 (2d10 + 4) Piercing damage plus 18 (4d8) Poison damage, and the target has the Poisoned condition until the start of the devil’s next turn. While Poisoned, the target can’t regain Hit Points.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 8}
  dex: {score: 16, mod: 3, save: 3}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 13, mod: 1, save: 5}
  wis: {score: 14, mod: 2, save: 6}
  cha: {score: 16, mod: 3, save: 7}
ac: 16
initiative: 7
hp: 161
max_hp: 161
hp_dice: 17d10+68
speed: 40 ft., Fly 40 ft.
skills: Deception +7, Insight +6
resistances: Cold
immunities: Fire, Poison; Poisoned
senses: Darkvision 120 ft. (unimpeded by magical Darkness); Passive Perception 12
languages: Infernal; telepathy 120 ft.
cr: 9
xp: 5000
proficiency: 4
attacks:
- name: Claw
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d8+4, type: slashing}
  reach: 10
- name: Infernal Sting
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d10+4, type: piercing}
  - {dice: 4d8, type: poison}
  reach: 10
kind: Large Fiend (Devil), Lawful Evil
```
