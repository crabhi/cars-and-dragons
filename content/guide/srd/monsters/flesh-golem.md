---
title: Flesh Golem
type: monster
summary: 'Medium Construct, Neutral. CR 5, AC 9, HP 127. Attacks: Slam +7.'
---
### Traits
**Aversion to Fire.** If the golem takes Fire damage, it has Disadvantage on attack rolls and ability checks until the end of its next turn.
**Berserk.** Whenever the golem starts its turn Bloodied, roll 1d6. On a 6, the golem goes berserk. On each of its turns while berserk, the golem attacks the nearest creature it can see. If no creature is near enough to move to and attack, the golem attacks an object. Once the golem goes berserk, it remains so until it is destroyed or it is no longer Bloodied. The golem’s creator, if within 60 feet of the berserk golem, can try to calm it by taking an action to make a DC 15 Charisma (Persuasion) check; the golem must be able to hear its creator. If this check succeeds, the golem ceases being berserk until the start of its next turn, at which point it resumes rolling for the Berserk trait again if it is still Bloodied.
**Immutable Form.** The golem can’t shape-shift.
**Lightning Absorption** . Whenever the golem is subjected to Lightning damage, it regains a number of Hit Points equal to the Lightning damage dealt.
**Magic Resistance.** The golem has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The golem makes two Slam attacks.
**Slam.** Melee Attack Roll: +7, reach 5 ft. Hit: 13 (2d8 + 4) Bludgeoning damage plus 4 (1d8) Lightning damage.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 9, mod: -1, save: -1}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 9
initiative: -1
hp: 127
max_hp: 127
hp_dice: 15d8+60
speed: 30 ft.
immunities: Lightning, Poison; Charmed, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Darkvision 60 ft.; Passive Perception 10
languages: Understands Common plus one other language but can’t speak
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Slam
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+4, type: bludgeoning}
  - {dice: 1d8, type: lightning}
  reach: 5
kind: Medium Construct, Neutral
```
