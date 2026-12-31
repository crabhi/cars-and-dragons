---
title: Vitriolic Sphere
type: spell
summary: Level 4 evocation spell. You point at a location within range, and a glowing, 1-foot-diameter ball of acid streaks there and explodes in a 20-foot-radius Sphere.
---
Level 4 Evocation (Sorcerer, Wizard)
Casting Time: Action
Range: 150 feet
Components: V, S, M (a drop of bile)
Duration: Instantaneous

You point at a location within range, and a glowing, 1-foot-diameter ball of acid streaks there and explodes in a 20-foot-radius Sphere. Each creature in that area makes a Dexterity saving throw. On a failed save, a creature takes 10d4 Acid damage and another 5d4 Acid damage at the end of its next turn. On a successful save, a creature takes half the initial damage only.
**Using a Higher-Level Spell Slot.** The initial damage increases by 2d4 for each spell slot level above 4.

```yaml stats
kind: Level 4 Evocation (Sorcerer, Wizard)
level: 4
school: evocation
classes: [Sorcerer, Wizard]
casting_time: Action
range: 150 feet
components: V, S, M (a drop of bile)
duration: Instantaneous
save: dex
damage:
- {dice: 10d4, type: acid}
- {dice: 5d4, type: acid}
```
