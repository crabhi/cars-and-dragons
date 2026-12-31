---
title: Wight
type: monster
summary: 'Medium Undead, Neutral Evil. CR 3, AC 14, HP 82. Attacks: Necrotic Sword +4, Necrotic Bow +4.'
---
### Traits
**Sunlight Sensitivity.** While in sunlight, the wight has Disadvantage on ability checks and attack rolls.

### Actions
**Multiattack.** The wight makes two attacks, using Necrotic Sword or Necrotic Bow in any combination. It can replace one attack with a use of Life Drain.
**Necrotic Sword.** Melee Attack Roll: +4, reach 5 ft. Hit: 6 (1d8 + 2) Slashing damage plus 4 (1d8) Necrotic damage.
**Necrotic Bow.** Ranged Attack Roll: +4, range 150/600 ft. Hit: 6 (1d8 + 2) Piercing damage plus 4 (1d8) Necrotic damage.
**Life Drain.** Constitution Saving Throw: DC 13, one creature within 5 feet. Failure: 6 (1d8 + 2) Necrotic damage, and the target’s Hit Point maximum decreases by an amount equal to the damage taken. A Humanoid slain by this attack rises 24 hours later as a Zombie under the wight’s control, unless the Humanoid is restored to life or its body is destroyed. The wight can have no more than twelve zombies under its control at a time.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 15, mod: 2, save: 2}
ac: 14
initiative: 4
hp: 82
max_hp: 82
hp_dice: 11d8+33
speed: 30 ft.
skills: Perception +3, Stealth +4
resistances: Necrotic
immunities: Poison; Exhaustion, Poisoned
gear: Studded Leather Armor
senses: Darkvision 60 ft.; Passive Perception 13
languages: Common plus one other language
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Necrotic Sword
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: slashing}
  - {dice: 1d8, type: necrotic}
  reach: 5
- name: Necrotic Bow
  kind: ranged
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  - {dice: 1d8, type: necrotic}
  range: [150, 600]
save_actions:
- name: Life Drain
  ability: con
  dc: 13
  damage:
  - {dice: 1d8+2, type: necrotic}
  half_on_save: false
kind: Medium Undead, Neutral Evil
```
