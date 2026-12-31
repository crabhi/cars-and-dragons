---
title: Prismatic Spray
type: spell
summary: Level 7 evocation spell. Eight rays of light flash from you in a 60-foot Cone. Each creature in the Cone makes a Dexterity saving throw.
---
Level 7 Evocation (Bard, Sorcerer, Wizard)
Casting Time: Action
Range: Self
Components: V, S
Duration: Instantaneous

Eight rays of light flash from you in a 60-foot Cone. Each creature in the Cone makes a Dexterity saving throw. For each target, roll 1d8 to determine which color ray affects it, consulting the Prismatic Rays table.
Prismatic Rays
1d8 Ray
1 | Red. Failed Save: 12d6 Fire damage. Successful
Save: Half as much damage.
2 | Orange. Failed Save: 12d6 Acid damage. Successful
Save: Half as much damage.
3 | Yellow. Failed Save: 12d6 Lightning damage. Suc-
cessful Save: Half as much damage.
4 | Green. Failed Save: 12d6 Poison damage. Success-
ful Save: Half as much damage.
1d8 Ray
5 | Blue. Failed Save: 12d6 Cold damage. Successful
Save: Half as much damage.
6 | Indigo. Failed Save: The target has the Restrained
condition and makes a Constitution saving throw
at the end of each of its turns. If it successfully
saves three times, the condition ends. If it fails
three times, it has the Petrified condition until it
is freed by an effect like the Greater Restoration
spell. The successes and failures needn’t be con-
secutive; keep track of both until the target col-
lects three of a kind.
7 | Violet. Failed Save: The target has the Blinded
condition and makes a Wisdom saving throw at
the start of your next turn. On a successful save,
the condition ends. On a failed save, the condi-
tion ends, and the creature teleports to another
plane of existence (GM’s choice).
8 | Special. The target is struck by two rays. Roll
twice, rerolling any 8.

```yaml stats
kind: Level 7 Evocation (Bard, Sorcerer, Wizard)
level: 7
school: evocation
classes: [Bard, Sorcerer, Wizard]
casting_time: Action
range: Self
components: V, S
duration: Instantaneous
save: dex
damage:
- {dice: 12d6, type: fire}
- {dice: 12d6, type: acid}
- {dice: 12d6, type: lightning}
- {dice: 12d6, type: poison}
- {dice: 12d6, type: cold}
```
