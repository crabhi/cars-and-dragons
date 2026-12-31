---
title: Flame Strike
type: spell
summary: Level 5 evocation spell. A vertical column of brilliant fire roars down from above.
---
Level 5 Evocation (Cleric)
Casting Time: Action
Range: 60 feet
Components: V, S, M (a pinch of sulfur)
Duration: Instantaneous

A vertical column of brilliant fire roars down from above. Each creature in a 10-foot-radius, 40-foothigh Cylinder centered on a point within range makes a Dexterity saving throw, taking 5d6 Fire damage and 5d6 Radiant damage on a failed save or half as much damage on a successful one.
**Using a Higher-Level Spell Slot.** The Fire damage and the Radiant damage increase by 1d6 for each spell slot level above 5.

```yaml stats
kind: Level 5 Evocation (Cleric)
level: 5
school: evocation
classes: [Cleric]
casting_time: Action
range: 60 feet
components: V, S, M (a pinch of sulfur)
duration: Instantaneous
save: dex
damage:
- {dice: 5d6, type: fire}
- {dice: 5d6, type: radiant}
half_on_save: true
```
