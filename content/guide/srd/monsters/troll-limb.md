---
title: Troll Limb
type: monster
summary: 'Small Giant, Chaotic Evil. CR 1/2, AC 13, HP 14. Attacks: Rend +6.'
---
### Traits
**Regeneration.** The limb regains 5 Hit Points at the start of each of its turns. If the limb takes Acid or Fire damage, this trait doesn’t function on the limb’s next turn. The limb dies only if it starts its turn with 0 Hit Points and doesn’t regenerate.
**Troll Spawn.** The limb uncannily has the same senses as a whole troll. If the limb isn’t destroyed within 24 hours, roll 1d12. On a 12, the limb turns into a Troll. Otherwise, the limb withers away.

### Actions
**Rend.** Melee Attack Roll: +6, reach 5 ft. Hit: 9 (2d4 + 4) Slashing damage.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 10, mod: 0, save: 0}
  int: {score: 1, mod: -5, save: -5}
  wis: {score: 9, mod: -1, save: -1}
  cha: {score: 1, mod: -5, save: -5}
ac: 13
initiative: 1
hp: 14
max_hp: 14
hp_dice: 4d6
speed: 20 ft.
senses: Darkvision 60 ft.; Passive Perception 9
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Rend
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d4+4, type: slashing}
  reach: 5
kind: Small Giant, Chaotic Evil
```
