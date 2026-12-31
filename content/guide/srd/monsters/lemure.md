---
title: Lemure
type: monster
summary: 'Medium Fiend (Devil), Lawful Evil. CR 0, AC 9, HP 9. Attacks: Vile Slime +2.'
---
### Traits
**Hellish Restoration.** If the lemure dies in the Nine Hells, it revives with all its Hit Points in 1d10 days unless it is killed by a creature under the effects of a Bless spell or its remains are sprinkled with Holy Water.

### Actions
**Vile Slime.** Melee Attack Roll: +2, reach 5 ft. Hit: 2 (1d4) Poison damage.

```yaml stats
abilities:
  str: {score: 10, mod: 0, save: 0}
  dex: {score: 5, mod: -3, save: -3}
  con: {score: 11, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 11, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 9
initiative: -3
hp: 9
max_hp: 9
hp_dice: 2d8
speed: 20 ft.
resistances: Cold
immunities: Fire, Poison; Charmed, Frightened, Poisoned
senses: Darkvision 120 ft. (unimpeded by magical Darkness); Passive Perception 10
languages: Understands Infernal but can’t speak
cr: 0
xp: 10
proficiency: 2
attacks:
- name: Vile Slime
  kind: melee
  bonus: 2
  damage:
  - {dice: 1d4, type: poison}
  reach: 5
kind: Medium Fiend (Devil), Lawful Evil
```
