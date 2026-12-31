---
title: Vampire Spawn
type: monster
summary: 'Medium or Small Undead, Neutral Evil. CR 5, AC 16, HP 90. Attacks: Claw +6.'
---
### Traits
**Spider Climb.** The vampire can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Vampire Weakness.** The vampire has these weaknesses:
**Forbiddance.** The vampire can’t enter a residence without an invitation from an occupant.
**Running Water.** The vampire takes 20 Acid damage if it ends its turn in running water.
**Stake to the Heart.** The vampire is destroyed if a weapon that deals Piercing damage is driven into the vampire’s heart while the vampire has the Incapacitated condition.
**Sunlight.** The vampire takes 20 Radiant damage if it starts its turn in sunlight. While in sunlight, it has Disadvantage on attack rolls and ability checks.

### Actions
**Multiattack.** The vampire makes two Claw attacks and uses Bite.
**Claw.** Melee Attack Roll: +6, reach 5 ft. Hit: 8 (2d4 + 3) Slashing damage. If the target is a Medium or smaller creature, it has the Grappled condition (escape DC 13) from one of two claws.
**Bite.** Constitution Saving Throw: DC 14, one creature within 5 feet that is willing or that has the Grappled, Incapacitated, or Restrained condition. Failure: 5 (1d4 + 3) Piercing damage plus 10 (3d6) Necrotic damage. The target’s Hit Point maximum decreases by an amount equal to the Necrotic damage taken, and the vampire regains Hit Points equal to that amount.

### Bonus Actions
**Deathless Agility.** The vampire takes the Dash or Disengage action.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 16, mod: 3, save: 6}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 3}
  cha: {score: 12, mod: 1, save: 1}
ac: 16
initiative: 3
hp: 90
max_hp: 90
hp_dice: 12d8+36
speed: 30 ft.
skills: Perception +3, Stealth +6
resistances: Necrotic
senses: Darkvision 60 ft.; Passive Perception 13
languages: Common plus one other language
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Claw
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d4+3, type: slashing}
  reach: 5
save_actions:
- name: Bite
  ability: con
  dc: 14
  damage:
  - {dice: 1d4+3, type: piercing}
  - {dice: 3d6, type: necrotic}
  half_on_save: false
kind: Medium or Small Undead, Neutral Evil
```
