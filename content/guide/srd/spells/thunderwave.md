---
title: Thunderwave
type: spell
summary: Level 1 evocation spell. You unleash a wave of thunderous energy. Each creature in a 15-foot Cube originating from you makes a Constitution saving throw.
---
Level 1 Evocation (Bard, Druid, Sorcerer, Wizard)
Casting Time: Action
Range: Self
Components: V, S
Duration: Instantaneous

You unleash a wave of thunderous energy. Each creature in a 15-foot Cube originating from you makes a Constitution saving throw. On a failed save, a creature takes 2d8 Thunder damage and is pushed 10 feet away from you. On a successful save, a creature takes half as much damage only.
In addition, unsecured objects that are entirely within the Cube are pushed 10 feet away from you, and a thunderous boom is audible within 300 feet.
**Using a Higher-Level Spell Slot.** The damage increases by 1d8 for each spell slot level above 1.

```yaml stats
kind: Level 1 Evocation (Bard, Druid, Sorcerer, Wizard)
level: 1
school: evocation
classes: [Bard, Druid, Sorcerer, Wizard]
casting_time: Action
range: Self
components: V, S
duration: Instantaneous
save: con
damage:
- {dice: 2d8, type: thunder}
half_on_save: true
higher: 1d8
```
