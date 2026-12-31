---
title: Harpy
type: monster
summary: 'Medium Monstrosity, Chaotic Evil. CR 1, AC 11, HP 38. Attacks: Claw +3.'
---
### Actions
**Claw.** Melee Attack Roll: +3, reach 5 ft. Hit: 6 (2d4 + 1) Slashing damage.
**Luring Song.** The harpy sings a magical melody, which lasts until the harpy’s Concentration ends on it. Wisdom Saving Throw: DC 11, each Humanoid and Giant in a 300-foot Emanation originating from the harpy when the song starts. Failure: The target has the Charmed condition until the song ends and repeats the save at the end of each of its turns. While Charmed, the target has the Incapacitated condition and ignores the Luring Song of other harpies. If the target is more than 5 feet from the harpy, the target moves on its turn toward the harpy by the most direct route, trying to get within 5 feet of the harpy. It doesn’t avoid Opportunity Attacks; however, before moving into damaging terrain (such as lava or a pit) and whenever it takes damage from a source other than the harpy, the target repeats the save. Success: The target is immune to this harpy’s Luring Song for 24 hours.

```yaml stats
abilities:
  str: {score: 12, mod: 1, save: 1}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 13, mod: 1, save: 1}
ac: 11
initiative: 1
hp: 38
max_hp: 38
hp_dice: 7d8+7
speed: 20 ft., Fly 40 ft.
senses: Passive Perception 10
languages: Common
cr: 1
xp: 200
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 3
  damage:
  - {dice: 2d4+1, type: slashing}
  reach: 5
kind: Medium Monstrosity, Chaotic Evil
```
