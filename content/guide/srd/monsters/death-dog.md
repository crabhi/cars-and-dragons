---
title: Death Dog
type: monster
summary: 'Medium Monstrosity, Neutral Evil. CR 1, AC 12, HP 39. Attacks: Bite +4.'
---
### Actions
**Multiattack.** The death dog makes two Bite attacks.
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 4 (1d4 + 2) Piercing damage. If the target is a creature, it is subjected to the following effect. Constitution Saving Throw: DC 12. First Failure: The target has the Poisoned condition. While Poisoned, the target’s Hit Point maximum doesn’t return to normal when finishing a Long Rest, and it repeats the save every 24 hours that elapse,
ending the effect on itself on a success. Subsequent Failures: The Poisoned target’s Hit Point maximum decreases by 5 (1d10).

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 3, mod: -4, save: -4}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 39
max_hp: 39
hp_dice: 6d8+12
speed: 40 ft.
skills: Perception +5, Stealth +4
immunities: Blinded, Charmed, Deafened, Frightened, Stunned, Unconscious
senses: Darkvision 120 ft.; Passive Perception 15
languages: None
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d4+2, type: piercing}
  reach: 5
kind: Medium Monstrosity, Neutral Evil
```
