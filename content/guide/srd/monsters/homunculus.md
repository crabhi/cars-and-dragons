---
title: Homunculus
type: monster
summary: 'Tiny Construct, Neutral. CR 0, AC 13, HP 4. Attacks: Bite +4.'
---
### Traits
**Telepathic Bond.** While the homunculus is on the same plane of existence as its master, the two of them can communicate telepathically with each other.

### Actions
**Bite.** Melee Attack Roll: +4, reach 5 ft. Hit: 1 Piercing damage, and the target is subjected to the following effect. Constitution Saving Throw: DC 12. Failure: The target has the Poisoned condition until the end of the homunculus’s next turn. Failure by 5 or More: The target has the Poisoned condition for 1 minute. While Poisoned, the target has the Unconscious condition, which ends early if the target takes any damage.

```yaml stats
abilities:
  str: {score: 4, mod: -3, save: -3}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 2}
  cha: {score: 7, mod: -2, save: 0}
ac: 13
initiative: 2
hp: 4
max_hp: 4
hp_dice: 1d4+2
speed: 20 ft., Fly 40 ft.
immunities: Poison; Charmed, Poisoned
senses: Darkvision 60 ft.; Passive Perception 10
languages: Understands Common plus one other language but can’t speak
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 4
  damage:
  - {dice: '1', type: piercing}
  reach: 5
kind: Tiny Construct, Neutral
```
