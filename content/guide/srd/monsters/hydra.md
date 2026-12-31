---
title: Hydra
type: monster
summary: 'Huge Monstrosity, Unaligned. CR 8, AC 15, HP 184. Attacks: Bite +8.'
---
### Traits
**Hold Breath.** The hydra can hold its breath for 1 hour.
**Multiple Heads.** The hydra has five heads. Whenever the hydra takes 25 damage or more on a single turn, one of its heads dies. The hydra dies if all its heads are dead. At the end of each of its turns when it has at least one living head, the hydra grows two heads for each of its heads that died since its last turn, unless it has taken Fire damage since its last turn. The hydra regains 20 Hit Points when it grows new heads.
**Reactive Heads.** For each head the hydra has beyond one, it gets an extra Reaction that can be used only for Opportunity Attacks.

### Actions
**Multiattack.** The hydra makes as many Bite attacks as it has heads.
**Bite.** Melee Attack Roll: +8, reach 10 ft. Hit: 10 (1d10 + 5) Piercing damage.

```yaml stats
abilities:
  str: {score: 20, mod: 5, save: 5}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 20, mod: 5, save: 5}
  int: {score: 2, mod: -4, save: -4}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 7, mod: -2, save: -2}
ac: 15
initiative: 4
hp: 184
max_hp: 184
hp_dice: 16d12+80
speed: 40 ft., Swim 40 ft.
skills: Perception +6
immunities: Blinded, Charmed, Deafened, Frightened, Stunned, Unconscious
senses: Darkvision 60 ft.; Passive Perception 16
languages: None
cr: 8
xp: 3900
proficiency: 3
attacks:
- name: Bite
  kind: melee
  bonus: 8
  damage:
  - {dice: 1d10+5, type: piercing}
  reach: 10
kind: Huge Monstrosity, Unaligned
```
