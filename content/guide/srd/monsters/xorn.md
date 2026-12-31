---
title: Xorn
type: monster
summary: 'Medium Elemental, Neutral. CR 5, AC 19, HP 84. Attacks: Bite +6, Claw +6.'
---
### Traits
**Earth Glide.** The xorn can burrow through nonmagical, unworked earth and stone. While doing so, the xorn doesn’t disturb the material it moves through.
**Treasure Sense.** The xorn can pinpoint the location of precious metals and stones within 60 feet of itself.

### Actions
**Multiattack.** The xorn makes one Bite attack and three Claw attacks.
**Bite.** Melee Attack Roll: +6, reach 5 ft. Hit: 17 (4d6 + 3) Piercing damage.
**Claw.** Melee Attack Roll: +6, reach 5 ft. Hit: 8 (1d10 + 3) Slashing damage.

### Bonus Actions
**Charge.** The xorn moves up to its Speed or Burrow Speed straight toward an enemy it can sense.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 22, mod: 6, save: 6}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 11, mod: 0, save: 0}
ac: 19
initiative: 0
hp: 84
max_hp: 84
hp_dice: 8d8+48
speed: 20 ft., Burrow 20 ft.
skills: Perception +6, Stealth +6
immunities: Poison; Paralyzed, Petrified, Poisoned
senses: Darkvision 60 ft., Tremorsense 60 ft.; Passive Perception 16
languages: Primordial (Terran)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 6
  damage:
  - {dice: 4d6+3, type: piercing}
  reach: 5
- name: Claw
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d10+3, type: slashing}
  reach: 5
kind: Medium Elemental, Neutral
```
