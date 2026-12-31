---
title: Black Pudding
type: monster
summary: 'Large Ooze, Unaligned. CR 4, AC 7, HP 68. Attacks: Dissolving Pseudopod +5.'
---
### Traits
**Amorphous.** The pudding can move through a space as narrow as 1 inch without expending extra movement to do so.
**Corrosive Form.** A creature that hits the pudding with a melee attack roll takes 4 (1d8) Acid damage. Nonmagical ammunition is destroyed immediately after hitting the pudding and dealing any damage. Any nonmagical weapon takes a cumulative −1 penalty to attack rolls immediately after dealing damage to the pudding and coming into contact with it. The weapon is destroyed if the penalty reaches −5. The penalty can be removed by casting the Mending spell on the weapon. In 1 minute, the pudding can eat through 2 feet of nonmagical wood or metal.
**Spider Climb.** The pudding can climb difficult surfaces, including along ceilings, without needing to make an ability check.

### Actions
**Dissolving Pseudopod.** Melee Attack Roll: +5, reach 10 ft. Hit: 17 (4d6 + 3) Acid damage. Nonmagical armor worn by the target takes a −1 penalty to the AC it offers. The armor is destroyed if the penalty reduces its AC to 10. The penalty can be removed by casting the Mending spell on the armor.

### Reactions
**Split.** Trigger: While the pudding is Large or Medium and has 10+ Hit Points, it becomes Bloodied or is subjected to Lightning or Slashing damage. Response: The pudding splits into two new Black Puddings. Each new pudding is one size smaller than the original pudding and acts on its Initiative. The original pudding’s Hit Points are divided evenly between the new puddings (round down).

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 5, mod: -3, save: -3}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 6, mod: -2, save: -2}
  cha: {score: 1, mod: -5, save: -5}
ac: 7
initiative: -3
hp: 68
max_hp: 68
hp_dice: 8d10+24
speed: 20 ft., Climb 20 ft.
immunities: Acid, Cold, Lightning, Slashing; Charmed, Deafened, Exhaustion, Frightened, Grappled, Prone, Restrained
senses: Blindsight 60 ft.; Passive Perception 8
languages: None
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Dissolving Pseudopod
  kind: melee
  bonus: 5
  damage:
  - {dice: 4d6+3, type: acid}
  reach: 10
kind: Large Ooze, Unaligned
```
