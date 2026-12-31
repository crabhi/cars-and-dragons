---
title: Bandit Captain
type: monster
summary: 'Medium or Small Humanoid, Neutral. CR 2, AC 15, HP 52. Attacks: Scimitar +5, Pistol +5.'
---
### Actions
**Multiattack.** The bandit makes two attacks, using Scimitar and Pistol in any combination.
**Scimitar.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Slashing damage.
**Pistol.** Ranged Attack Roll: +5, range 30/90 ft. Hit: 8 (1d10 + 3) Piercing damage.

### Reactions
**Parry.** Trigger: The bandit is hit by a melee attack roll while holding a weapon. Response: The bandit adds 2 to its AC against that attack, possibly causing it to miss.

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 4}
  dex: {score: 16, mod: 3, save: 5}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 14, mod: 2, save: 2}
ac: 15
initiative: 3
hp: 52
max_hp: 52
hp_dice: 8d8+16
speed: 30 ft.
skills: Athletics +4, Deception +4
gear: Pistol, Scimitar, Studded Leather Armor
senses: Passive Perception 10
languages: Common, Thieves’ Cant
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Scimitar
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: slashing}
  reach: 5
- name: Pistol
  kind: ranged
  bonus: 5
  damage:
  - {dice: 1d10+3, type: piercing}
  range: [30, 90]
kind: Medium or Small Humanoid, Neutral
```
