---
title: Sunburst
type: spell
summary: Level 8 evocation spell. Brilliant sunlight flashes in a 60-foot-radius Sphere centered on a point you choose within range. Each creature in the Sphere makes a Constitution saving throw.
---
Level 8 Evocation (Cleric, Druid, Sorcerer, Wizard)
Casting Time: Action
Range: 150 feet
Components: V, S, M (a piece of sunstone)
Duration: Instantaneous

Brilliant sunlight flashes in a 60-foot-radius Sphere centered on a point you choose within range. Each creature in the Sphere makes a Constitution saving throw. On a failed save, a creature takes 12d6 Radiant damage and has the Blinded condition for 1 minute. On a successful save, it takes half as much damage only.
A creature Blinded by this spell makes another Constitution saving throw at the end of each of its turns, ending the effect on itself on a success.
This spell dispels Darkness in its area that was created by any spell.

```yaml stats
kind: Level 8 Evocation (Cleric, Druid, Sorcerer, Wizard)
level: 8
school: evocation
classes: [Cleric, Druid, Sorcerer, Wizard]
casting_time: Action
range: 150 feet
components: V, S, M (a piece of sunstone)
duration: Instantaneous
save: con
damage:
- {dice: 12d6, type: radiant}
half_on_save: true
```
