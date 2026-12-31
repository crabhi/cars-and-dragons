---
title: Befuddlement
type: spell
summary: Level 8 enchantment spell. You blast the mind of a creature that you can see within range. The target makes an Intelligence saving throw.
---
Level 8 Enchantment (Bard, Druid, Warlock, Wizard)
Casting Time: Action
Range: 150 feet
Components: V, S, M (a key ring with no keys)
Duration: Instantaneous

You blast the mind of a creature that you can see within range. The target makes an Intelligence saving throw.
On a failed save, the target takes 10d12 Psychic damage and can’t cast spells or take the Magic action. At the end of every 30 days, the target repeats
the save, ending the effect on a success. The effect can also be ended by the Greater Restoration, Heal, or Wish spell.
On a successful save, the target takes half as much damage only.

```yaml stats
kind: Level 8 Enchantment (Bard, Druid, Warlock, Wizard)
level: 8
school: enchantment
classes: [Bard, Druid, Warlock, Wizard]
casting_time: Action
range: 150 feet
components: V, S, M (a key ring with no keys)
duration: Instantaneous
save: int
damage:
- {dice: 10d12, type: psychic}
half_on_save: true
```
