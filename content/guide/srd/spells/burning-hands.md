---
title: Burning Hands
type: spell
summary: Level 1 evocation spell. A thin sheet of flames shoots forth from you.
---
Level 1 Evocation (Sorcerer, Wizard)
Casting Time: Action
Range: Self
Components: V, S
Duration: Instantaneous

A thin sheet of flames shoots forth from you. Each creature in a 15-foot Cone makes a Dexterity saving throw, taking 3d6 Fire damage on a failed save or half as much damage on a successful one.
Flammable objects in the Cone that aren’t being worn or carried start burning.
**Using a Higher-Level Spell Slot.** The damage increases by 1d6 for each spell slot level above 1.

```yaml stats
kind: Level 1 Evocation (Sorcerer, Wizard)
level: 1
school: evocation
classes: [Sorcerer, Wizard]
casting_time: Action
range: Self
components: V, S
duration: Instantaneous
save: dex
damage:
- {dice: 3d6, type: fire}
half_on_save: true
higher: 1d6
```
