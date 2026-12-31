---
title: Nalfeshnee
type: monster
summary: 'Large Fiend (Demon), Chaotic Evil. CR 13, AC 18, HP 184. Attacks: Rend +10.'
---
### Traits
**Demonic Restoration.** If the nalfeshnee dies outside the Abyss, its body dissolves into ichor, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Abyss.
**Magic Resistance.** The nalfeshnee has Advantage on saving throws against spells and other magical effects.

### Actions
**Multiattack.** The nalfeshnee makes three Rend attacks.
**Rend.** Melee Attack Roll: +10, reach 10 ft. Hit: 16 (2d10 + 5) Slashing damage plus 11 (2d10) Force damage.
**Teleport.** The nalfeshnee teleports up to 120 feet to an unoccupied space it can see.

### Bonus Actions
**Horror Nimbus (Recharge 5–6).** Wisdom Saving Throw: DC 15, each creature in a 15-foot Emanation originating from the nalfeshnee. Failure: 28 (8d6) Psychic damage, and the target has the Frightened condition for 1 minute, until it takes damage, or until it ends its turn with the nalfeshnee out of line of sight. Success: The target is immune to this nalfeshnee’s Horror Nimbus for 24 hours.

### Reactions
**Pursuit.** Trigger: Another creature the nalfeshnee can see ends its move within 120 feet of the nalfeshnee. Response: The nalfeshnee uses Teleport, but its destination space must be within 10 feet of the triggering creature.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 22, mod: 6, save: 11}
  int: {score: 19, mod: 4, save: 9}
  wis: {score: 12, mod: 1, save: 6}
  cha: {score: 15, mod: 2, save: 7}
ac: 18
initiative: 5
hp: 184
max_hp: 184
hp_dice: 16d10+96
speed: 20 ft., Fly 30 ft.
resistances: Cold, Fire, Lightning
immunities: Poison; Frightened, Poisoned
senses: Truesight 120 ft.; Passive Perception 11
languages: Abyssal; telepathy 120 ft.
cr: 13
xp: 10000
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d10+5, type: slashing}
  - {dice: 2d10, type: force}
  reach: 10
save_actions:
- name: Horror Nimbus (Recharge 5–6)
  ability: wis
  dc: 15
  damage:
  - {dice: 8d6, type: psychic}
  half_on_save: false
kind: Large Fiend (Demon), Chaotic Evil
```
