---
title: Blight
type: spell
summary: Level 4 necromancy spell. A creature that you can see within range makes a Constitution saving throw, taking 8d8 Necrotic damage on a failed save or half as much damage on a successful one.
---
Level 4 Necromancy (Druid, Sorcerer, Warlock, Wizard)
Casting Time: Action
Range: 30 feet
Components: V, S
Duration: Instantaneous

A creature that you can see within range makes a Constitution saving throw, taking 8d8 Necrotic damage on a failed save or half as much damage on a successful one. A Plant creature automatically fails the save.
Alternatively, target a nonmagical plant that isn’t a creature, such as a tree or shrub. It doesn’t make a save; it simply withers and dies.
**Using a Higher-Level Spell Slot.** The damage increases by 1d8 for each spell slot level above 4.

```yaml stats
kind: Level 4 Necromancy (Druid, Sorcerer, Warlock, Wizard)
level: 4
school: necromancy
classes: [Druid, Sorcerer, Warlock, Wizard]
casting_time: Action
range: 30 feet
components: V, S
duration: Instantaneous
save: con
damage:
- {dice: 8d8, type: necrotic}
half_on_save: true
higher: 1d8
```
