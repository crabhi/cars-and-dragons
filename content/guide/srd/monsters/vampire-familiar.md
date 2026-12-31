---
title: Vampire Familiar
type: monster
summary: 'Medium or Small Humanoid, Neutral Evil. CR 3, AC 15, HP 65. Attacks: Umbral Dagger +5.'
---
### Traits
**Vampiric Connection.** While the familiar and its vampire master are on the same plane of existence, the vampire can communicate with the familiar telepathically, and the vampire can perceive through the familiar’s senses.

### Actions
**Multiattack.** The familiar makes two Umbral Dagger attacks.
**Umbral Dagger.** Melee or Ranged Attack Roll: +5, reach 5 ft. or range 20/60 ft. Hit: 5 (1d4 + 3) Piercing damage plus 7 (3d4) Necrotic damage. If the target is reduced to 0 Hit Points by this attack, the target becomes Stable but has the Poisoned condition for 1 hour. While it has the Poisoned condition, the target has the Paralyzed condition.

### Bonus Actions
**Deathless Agility.** The familiar takes the Dash or Disengage action.

```yaml stats
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 16, mod: 3, save: 5}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 2}
  cha: {score: 14, mod: 2, save: 2}
ac: 15
initiative: 5
hp: 65
max_hp: 65
hp_dice: 10d8+20
speed: 30 ft., Climb 30 ft.
skills: Perception +4, Persuasion +4, Stealth +7
resistances: Necrotic
immunities: Charmed (except from its vampire master)
gear: Daggers (10)
senses: Darkvision 60 ft.; Passive Perception 14
languages: Common plus one other language
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Umbral Dagger
  kind: melee or ranged
  bonus: 5
  damage:
  - {dice: 1d4+3, type: piercing}
  - {dice: 3d4, type: necrotic}
  reach: 5
  range: [20, 60]
kind: Medium or Small Humanoid, Neutral Evil
```
