---
title: Mind Spike
type: spell
summary: Level 2 divination spell. You drive a spike of psionic energy into the mind of one creature you can see within range.
---
Level 2 Divination (Sorcerer, Warlock, Wizard)
Casting Time: Action
Range: 120 feet
Components: S
Duration: Concentration, up to 1 hour

You drive a spike of psionic energy into the mind of one creature you can see within range. The target makes a Wisdom saving throw, taking 3d8 Psychic damage on a failed save or half as much damage on a successful one. On a failed save, you also always know the target’s location until the spell ends, but only while the two of you are on the same plane of existence. While you have this knowledge, the target can’t become hidden from you, and if it has the Invisible condition, it gains no benefit from that condition against you.
**Using a Higher-Level Spell Slot.** The damage increases by 1d8 for each spell slot level above 2.

```yaml stats
kind: Level 2 Divination (Sorcerer, Warlock, Wizard)
level: 2
school: divination
classes: [Sorcerer, Warlock, Wizard]
casting_time: Action
range: 120 feet
components: S
duration: Concentration, up to 1 hour
save: wis
damage:
- {dice: 3d8, type: psychic}
half_on_save: true
higher: 1d8
```
