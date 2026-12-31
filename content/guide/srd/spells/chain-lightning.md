---
title: Chain Lightning
type: spell
summary: Level 6 evocation spell. You launch a lightning bolt toward a target you can see within range.
---
Level 6 Evocation (Sorcerer, Wizard)
Casting Time: Action
Range: 150 feet
Components: V, S, M (three silver pins)
Duration: Instantaneous

You launch a lightning bolt toward a target you can see within range. Three bolts then leap from that target to as many as three other targets of your choice, each of which must be within 30 feet of the first target. A target can be a creature or an object and can be targeted by only one of the bolts.
Each target makes a Dexterity saving throw, taking 10d8 Lightning damage on a failed save or half as much damage on a successful one.
**Using a Higher-Level Spell Slot.** One additional bolt leaps from the first target to another target for each spell slot level above 6.

```yaml stats
kind: Level 6 Evocation (Sorcerer, Wizard)
level: 6
school: evocation
classes: [Sorcerer, Wizard]
casting_time: Action
range: 150 feet
components: V, S, M (three silver pins)
duration: Instantaneous
save: dex
damage:
- {dice: 10d8, type: lightning}
half_on_save: true
```
