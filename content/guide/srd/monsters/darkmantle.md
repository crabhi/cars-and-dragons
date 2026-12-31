---
title: Darkmantle
type: monster
summary: 'Small Aberration, Unaligned. CR 1/2, AC 11, HP 22. Attacks: Crush +5.'
---
### Actions
**Crush.** Melee Attack Roll: +5, reach 5 ft. Hit: 6 (1d6 + 3) Bludgeoning damage, and the darkmantle attaches to the target. If the target is a Medium or smaller creature and the darkmantle had Advantage on the attack roll, it covers the target, which has the Blinded condition and is suffocating while the darkmantle is attached in this way. While attached to a target, the darkmantle can attack only the target but has Advantage on its attack rolls. Its Speed becomes 0, it can’t benefit from any bonus to its Speed, and it moves with the target. A creature can take an action to try to detach the darkmantle from itself, doing so with a successful DC 13 Strength (Athletics) check. On its turn, the darkmantle can detach itself by using 5 feet of movement.
**Darkness Aura (1/Day).** Magical Darkness fills a 15-foot Emanation originating from the darkmantle. This effect lasts while the darkmantle maintains Concentration on it, up to 10 minutes. Darkvision can’t penetrate this area, and no light can illuminate it.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 5, mod: -3, save: -3}
ac: 11
initiative: 3
hp: 22
max_hp: 22
hp_dice: 5d6+5
speed: 10 ft., Fly 30 ft.
skills: Stealth +3
senses: Blindsight 60 ft.; Passive Perception 10
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Crush
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: bludgeoning}
  reach: 5
kind: Small Aberration, Unaligned
```
