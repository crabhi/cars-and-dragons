---
title: Raven
type: monster
summary: 'Tiny Beast, Unaligned. CR 0, AC 12, HP 2. Attacks: Beak +4.'
---
### Traits
**Mimicry.** The raven can mimic simple sounds it has heard, such as a whisper or chitter. A hearer can discern the sounds are imitations with a successful DC 10 Wisdom (Insight) check.

### Actions
**Beak.** Melee Attack Roll: +4, reach 5 ft. Hit: 1 Piercing damage.

```yaml stats
abilities:
  str: {score: 2, mod: -4, save: -4}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 5, mod: -3, save: -3}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 6, mod: -2, save: -2}
ac: 12
initiative: 2
hp: 2
max_hp: 2
hp_dice: 1d4
speed: 10 ft., Fly 50 ft.
skills: Perception +3
senses: Passive Perception 13
languages: None
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Beak
  kind: melee
  bonus: 4
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Beast, Unaligned
```
