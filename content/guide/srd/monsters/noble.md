---
title: Noble
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 1/8, AC 15, HP 9. Attacks: Rapier +3.'
---
### Actions
**Rapier.** Melee Attack Roll: +3, reach 5 ft. Hit: 5 (1d8 + 1) Piercing damage.

### Reactions
**Parry.** Trigger: The noble is hit by a melee attack roll while holding a weapon. Response: The noble adds 2 to its AC against that attack, possibly causing it to miss.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 16, mod: 3, save: 3}
ac: 15
initiative: 1
hp: 9
max_hp: 9
hp_dice: 2d8
speed: 30 ft.
skills: Deception +5, Insight +4, Persuasion +5
gear: Breastplate, Rapier
senses: Passive Perception 12
languages: Common plus two other languages
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Rapier
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d8+1, type: piercing}
  reach: 5
kind: Medium or Small Humanoid, Neutral
```
