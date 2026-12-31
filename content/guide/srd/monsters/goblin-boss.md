---
title: Goblin Boss
type: monster
summary: 'Small Fey (Goblinoid), Chaotic Neutral. CR 1, AC 17, HP 21. Attacks: Scimitar +4, Shortbow +4.'
---
### Actions
**Multiattack.** The goblin makes two attacks, using Scimitar or Shortbow in any combination.
**Scimitar.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Slashing damage, plus 2 (1d4) Slashing damage if the attack roll had Advantage.
**Shortbow.** Ranged Attack Roll: +4, range 80/320 ft. Hit: 5 (1d6 + 2) Piercing damage, plus 2 (1d4) Piercing damage if the attack roll had Advantage.

### Bonus Actions
**Nimble Escape.** The goblin takes the Disengage or Hide action.

### Reactions
**Redirect Attack.** Trigger: A creature the goblin can see makes an attack roll against it. Response: The goblin chooses a Small or Medium ally within 5 feet of itself. The goblin and that ally swap places, and the ally becomes the target of the attack instead.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 8, mod: -1, save: -1}
  cha: {score: 10, mod: 0, save: 0}
ac: 17
initiative: 2
hp: 21
max_hp: 21
hp_dice: 6d6
speed: 30 ft.
skills: Stealth +6
gear: Chain Shirt, Scimitar, Shield, Shortbow
senses: Darkvision 60 ft.; Passive Perception 9
languages: Common, Goblin
cr: 1
xp: 200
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
