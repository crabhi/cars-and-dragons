---
title: Fire Elemental
type: monster
summary: 'Large Elemental, Neutral. CR 5, AC 13, HP 93. Attacks: Burn +6.'
---
### Traits
**Fire Aura.** At the end of each of the elemental’s turns, each creature in a 10-foot Emanation originating from the elemental takes 5 (1d10) Fire damage. Creatures and flammable objects in the Emanation start burning.
**Fire Form.** The elemental can move through a space as narrow as 1 inch without expending extra movement to do so, and it can enter a creature’s space and stop there. The first time it enters a creature’s space on a turn, that creature takes 5 (1d10) Fire damage.
**Illumination.** The elemental sheds Bright Light in a 30foot radius and Dim Light for an additional 30 feet.
**Water Susceptibility.** The elemental takes 3 (1d6) Cold damage for every 5 feet the elemental moves in water or for every gallon of water splashed on it.

### Actions
**Multiattack.** The elemental makes two Burn attacks.
**Burn.** Melee Attack Roll: +6, reach 5 ft. Hit: 10 (2d6 + 3) Fire damage. If the target is a creature or a flammable object, it starts burning.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 7, mod: -2, save: -2}
ac: 13
initiative: 3
hp: 93
max_hp: 93
hp_dice: 11d10+33
speed: 50 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Fire, Poison; Exhaustion, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 60 ft.; Passive Perception 10
languages: Primordial (Ignan)
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Burn
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+3, type: fire}
  reach: 5
kind: Large Elemental, Neutral
```
