---
title: Rust Monster
type: monster
summary: 'Medium Monstrosity, Unaligned. CR 1/2, AC 14, HP 33. Attacks: Bite +3.'
---
### Traits
**Iron Scent.** The rust monster can pinpoint the location of ferrous metal within 30 feet of itself.

### Actions
**Multiattack.** The rust monster makes one Bite attack and uses Antennae twice.
**Bite.** Melee Attack Roll: +3, reach 5 ft. Hit: 5 (1d8 + 1) Piercing damage.
**Antennae.** The rust monster targets one nonmagical metal object—armor or a weapon—worn or carried by a creature within 5 feet of itself. Dexterity Saving Throw: DC 11, the creature with the object. Failure: The object takes a −1 penalty to the AC it offers (armor) or to its attack rolls (weapon). Armor is destroyed if the penalty reduces its AC to 10, and a weapon is destroyed if its penalty reaches −5. The penalty can be removed by casting the Mending spell on the armor or weapon.
**Destroy Metal.** The rust monster touches a nonmagical metal object within 5 feet of itself that isn’t being worn or carried. The touch destroys a 1-foot Cube of the object.

### Reactions
**Reflexive Antennae.** Trigger: An attack roll hits the rust monster. Response: The rust monster uses Antennae.

```yaml stats
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 14
initiative: 1
hp: 33
max_hp: 33
hp_dice: 6d8+6
speed: 40 ft.
senses: Darkvision 60 ft.; Passive Perception 11
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d8+1, type: piercing}
  reach: 5
kind: Medium Monstrosity, Unaligned
```
