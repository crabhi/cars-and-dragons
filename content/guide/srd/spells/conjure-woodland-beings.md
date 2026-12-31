---
title: Conjure Woodland Beings
type: spell
summary: Level 4 conjuration spell. You conjure nature spirits that flit around you in a 10-foot Emanation for the duration.
---
Level 4 Conjuration (Druid, Ranger)
Casting Time: Action
Range: Self
Components: V, S
Duration: Concentration, up to 10 minutes

You conjure nature spirits that flit around you in a 10-foot Emanation for the duration. Whenever the Emanation enters the space of a creature you can see and whenever a creature you can see enters the Emanation or ends its turn there, you can force that creature to make a Wisdom saving throw. The creature takes 5d8 Force damage on a failed save or half as much damage on a successful one. A creature makes this save only once per turn.
In addition, you can take the Disengage action as a Bonus Action for the spell’s duration.
**Using a Higher-Level Spell Slot.** The damage increases by 1d8 for each spell slot level above 4.

```yaml stats
kind: Level 4 Conjuration (Druid, Ranger)
level: 4
school: conjuration
classes: [Druid, Ranger]
casting_time: Action
range: Self
components: V, S
duration: Concentration, up to 10 minutes
save: wis
damage:
- {dice: 5d8, type: force}
half_on_save: true
higher: 1d8
```
