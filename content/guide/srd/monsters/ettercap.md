---
title: Ettercap
type: monster
summary: 'Medium Monstrosity, Neutral Evil. CR 2, AC 13, HP 44. Attacks: Bite +4, Claw +4.'
---
### Traits
**Spider Climb.** The ettercap can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Web Walker.** The ettercap ignores movement restrictions caused by webs, and the ettercap knows the location of any other creature in contact with the same web.

### Actions
**Multiattack.** The ettercap makes one Bite attack and one Claw attack.
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage plus 2 (1d4) Poison damage, and the target has the Poisoned condition until the start of the ettercap’s next turn.
**Claw.** Melee Attack Roll: +4, reach 5 ft. Hit: 7 (2d4 + 2) Slashing damage.
**Web Strand (Recharge 5–6).** Dexterity Saving Throw: DC 12, one Large or smaller creature the ettercap can see within 30 feet. Failure: The target has the Restrained condition until the web is destroyed (AC 10; HP 5; Vulnerability to Fire damage; Immunity to Bludgeoning, Poison, and Psychic damage).

### Bonus Actions
**Reel.** The ettercap pulls one creature within 30 feet of itself that is Restrained by its Web Strand up to 25 feet straight toward itself.

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
ac: 13
initiative: 2
hp: 44
max_hp: 44
hp_dice: 8d8+8
speed: 30 ft., Climb 30 ft.
skills: Perception +3, Stealth +4, Survival +3
senses: Darkvision 60 ft.; Passive Perception 13
languages: None
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 1d4, type: poison}
  reach: 5
- name: Claw
  kind: melee
  bonus: 4
  damage:
  - {dice: 2d4+2, type: slashing}
  reach: 5
save_actions:
- name: Web Strand (Recharge 5–6)
  ability: dex
  dc: 12
  damage: []
  half_on_save: false
kind: Medium Monstrosity, Neutral Evil
```
