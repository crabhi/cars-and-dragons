---
title: Gladiator
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 5, AC 16, HP 112. Attacks: Spear +7.'
---
### Actions
**Multiattack.** The gladiator makes three Spear attacks. It can replace one attack with a use of Shield Bash.
**Spear.** Melee or Ranged Attack Roll: +7, reach 5 ft. or range 20/60 ft. Hit: 11 (2d6 + 4) Piercing damage.
**Shield Bash.** Strength Saving Throw: DC 15, one creature within 5 feet that the gladiator can see. Failure: 9 (2d4 + 4) Bludgeoning damage. If the target is a Medium or smaller creature, it has the Prone condition.

### Reactions
**Parry.** Trigger: The gladiator is hit by a melee attack roll while holding a weapon. Response: The gladiator adds 3 to its AC against that attack, possibly causing it to miss.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 7}
  dex: {score: 15, mod: 2, save: 5}
  con: {score: 16, mod: 3, save: 6}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 4}
  cha: {score: 15, mod: 2, save: 2}
ac: 16
initiative: 5
hp: 112
max_hp: 112
hp_dice: 15d8+45
speed: 30 ft.
skills: Athletics +10, Performance +5
gear: Shield, Spears (3), Studded Leather Armor
senses: Passive Perception 11
languages: Common
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Spear
  kind: melee or ranged
  bonus: 7
  damage:
  - {dice: 2d6+4, type: piercing}
  reach: 5
  range: [20, 60]
save_actions:
- name: Shield Bash
  ability: str
  dc: 15
  damage:
  - {dice: 2d4+4, type: bludgeoning}
  half_on_save: false
kind: Medium or Small Humanoid, Neutral
```
