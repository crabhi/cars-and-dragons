---
title: Goblin Warrior
type: monster
summary: 'Small Fey (Goblinoid), Chaotic Neutral. CR 1/4, AC 15, HP 10. Attacks: Scimitar +4, Shortbow +4.'
---
### Actions
**Scimitar.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Slashing damage, plus 2 (1d4) Slashing damage if the attack roll had Advantage.
**Shortbow.** Ranged Attack Roll: +4, range 80/320 ft. Hit: 5 (1d6 + 2) Piercing damage, plus 2 (1d4) Piercing damage if the attack roll had Advantage.

### Bonus Actions
**Nimble Escape.** The goblin takes the Disengage or Hide action.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 8, mod: -1, save: -1}
ac: 15
initiative: 2
hp: 10
max_hp: 10
hp_dice: 3d6
speed: 30 ft.
skills: Stealth +6
gear: Leather Armor, Scimitar, Shield, Shortbow
senses: Darkvision 60 ft.; Passive Perception 9
languages: Common, Goblin
cr: 0.25
xp: 50
proficiency: 2
attacks:
- name: Scimitar
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: slashing}
  - {dice: 1d4, type: slashing, when: if the attack roll had Advantage}
  reach: 5
- name: Shortbow
  kind: ranged
  bonus: 4
  damage:
  - {dice: 1d6+2, type: piercing}
  - {dice: 1d4, type: piercing, when: if the attack roll had Advantage}
  range: [80, 320]
kind: Small Fey (Goblinoid), Chaotic Neutral
```
