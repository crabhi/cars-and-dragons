---
title: Harm
type: spell
summary: Level 6 necromancy spell. You unleash virulent magic on a creature you can see within range. The target makes a Constitution saving throw.
---
Level 6 Necromancy (Cleric)
Casting Time: Action
Range: 60 feet
Components: V, S
Duration: Instantaneous

You unleash virulent magic on a creature you can see within range. The target makes a Constitution saving throw. On a failed save, it takes 14d6 Necrotic damage, and its Hit Point maximum is reduced by an amount equal to the Necrotic damage it took. On a successful save, it takes half as much damage only. This spell can’t reduce a target’s Hit Point maximum below 1.

```yaml stats
kind: Level 6 Necromancy (Cleric)
level: 6
school: necromancy
classes: [Cleric]
casting_time: Action
range: 60 feet
components: V, S
duration: Instantaneous
save: con
damage:
- {dice: 14d6, type: necrotic}
half_on_save: true
```
