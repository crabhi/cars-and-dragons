---
title: Inflict Wounds
type: spell
summary: Level 1 necromancy spell. A creature you touch makes a Constitution saving throw, taking 2d10 Necrotic damage on a failed save or half as much damage on a successful one.
---
Level 1 Necromancy (Cleric)
Casting Time: Action
Range: Touch
Components: V, S
Duration: Instantaneous

A creature you touch makes a Constitution saving throw, taking 2d10 Necrotic damage on a failed save or half as much damage on a successful one.
**Using a Higher-Level Spell Slot.** The damage increases by 1d10 for each spell slot level above 1.

```yaml stats
kind: Level 1 Necromancy (Cleric)
level: 1
school: necromancy
classes: [Cleric]
casting_time: Action
range: Touch
components: V, S
duration: Instantaneous
save: con
damage:
- {dice: 2d10, type: necrotic}
half_on_save: true
higher: 1d10
```
