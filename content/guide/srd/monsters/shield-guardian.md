---
title: Shield Guardian
type: monster
summary: 'Large Construct, Unaligned. CR 7, AC 17, HP 142. Attacks: Fist +7.'
---
### Traits
**Bound.** The guardian is magically bound to an amulet. While the guardian and its amulet are on the same plane of existence, the amulet’s wearer can telepathically call the guardian to travel to it, and the guardian knows the distance and direction to the amulet. If the guardian is within 60 feet of the amulet’s wearer, half of any damage the wearer takes (round up) is transferred to the guardian.
**Regeneration.** The guardian regains 10 Hit Points at the start of each of its turns if it has at least 1 Hit Point.
**Spell Storing.** A spellcaster who wears the guardian’s amulet can cause the guardian to store one spell of level 4 or lower. To do so, the wearer must cast the spell on the guardian while within 5 feet of it. The spell has no effect but is stored within the guardian. Any previously stored spell is lost when a new spell is stored. The guardian can cast the spell stored with any parameters set by the original caster, requiring no spell components and using the caster’s spellcasting ability. The stored spell is then lost.

### Actions
**Multiattack.** The guardian makes two Fist attacks.
**Fist.** Melee Attack Roll: +7, reach 10 ft. Hit: 11 (2d6 + 4) Bludgeoning damage plus 7 (2d6) Force damage.

### Reactions
**Protection.** Trigger: An attack roll hits the wearer of the guardian’s amulet while the wearer is within 5 feet of the guardian. Response: The wearer gains a +5 bonus to AC, including against the triggering attack and possibly causing it to miss, until the start of the guardian’s next turn.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 8, mod: -1, save: -1}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 7, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 3, mod: -4, save: -4}
ac: 17
initiative: -1
hp: 142
max_hp: 142
hp_dice: 15d10+60
speed: 30 ft.
immunities: Poison; Charmed, Exhaustion, Frightened, Paralyzed, Petrified, Poisoned
senses: Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 10
languages: Understands commands given in any language but can’t speak
cr: 7
xp: 2900
proficiency: 3
attacks:
- name: Fist
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d6+4, type: bludgeoning}
  - {dice: 2d6, type: force}
  reach: 10
kind: Large Construct, Unaligned
```
