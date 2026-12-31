---
title: Insect Plague
type: spell
summary: Level 5 conjuration spell. Swarming locusts fill a 20-foot-radius Sphere centered on a point you choose within range.
---
Level 5 Conjuration (Cleric, Druid, Sorcerer)
Casting Time: Action
Range: 300 feet
Components: V, S, M (a locust)
Duration: Concentration, up to 10 minutes

Swarming locusts fill a 20-foot-radius Sphere centered on a point you choose within range. The Sphere remains for the duration, and its area is Lightly Obscured and Difficult Terrain.
When the swarm appears, each creature in it makes a Constitution saving throw, taking 4d10 Piercing damage on a failed save or half as much damage on a successful one. A creature also makes this save when it enters the spell’s area for the first time on a turn or ends its turn there. A creature makes this save only once per turn.
**Using a Higher-Level Spell Slot.** The damage increases by 1d10 for each spell slot level above 5.

```yaml stats
kind: Level 5 Conjuration (Cleric, Druid, Sorcerer)
level: 5
school: conjuration
classes: [Cleric, Druid, Sorcerer]
casting_time: Action
range: 300 feet
components: V, S, M (a locust)
duration: Concentration, up to 10 minutes
save: con
damage:
- {dice: 4d10, type: piercing}
half_on_save: true
higher: 1d10
```
