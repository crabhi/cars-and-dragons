---
title: Couatl
type: monster
summary: 'Medium Celestial, Lawful Good. CR 4, AC 19, HP 60. Attacks: Bite +7.'
---
### Traits
**Shielded Mind.** The couatl’s thoughts can’t be read by any means, and other creatures can communicate with it telepathically only if it allows them.

### Actions
**Bite.** Melee Attack Roll: +7, reach 5 ft. Hit: 11 (1d12 + 5) Piercing damage, and the target has the Poisoned condition until the end of the couatl’s next turn.
**Constrict.** Strength Saving Throw: DC 15, one Medium or smaller creature the couatl can see within 5 feet. Failure: 8 (1d6 + 5) Bludgeoning damage. The target has the Grappled condition (escape DC 13), and it has the Restrained condition until the grapple ends.
**Spellcasting.** The couatl casts one of the following spells, requiring no spell components and using Wisdom as the spellcasting ability (spell save DC 15):
**At Will:** Detect Evil and Good, Detect Magic, Detect Thoughts, Shapechange (Beast or Humanoid form only, no Temporary Hit Points gained from the spell, and no Concentration or Temporary Hit Points required to maintain the spell)
**1/Day Each:** Create Food and Water, Dream, Greater Restoration, Scrying, Sleep

### Bonus Actions
**Divine Aid (2/Day).** The couatl casts Bless, Lesser Restoration, or Sanctuary, requiring no spell components and using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 20, mod: 5, save: 5}
  con: {score: 17, mod: 3, save: 5}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 20, mod: 5, save: 7}
  cha: {score: 18, mod: 4, save: 4}
ac: 19
initiative: 5
hp: 60
max_hp: 60
hp_dice: 8d8+24
speed: 30 ft., Fly 90 ft.
resistances: Bludgeoning, Piercing, Slashing
immunities: Psychic, Radiant
senses: Truesight 120 ft.; Passive Perception 15
languages: All; telepathy 120 ft.
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Bite
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d12+5, type: piercing}
  reach: 5
save_actions:
- name: Constrict
  ability: str
  dc: 15
  damage:
  - {dice: 1d6+5, type: bludgeoning}
  half_on_save: false
kind: Medium Celestial, Lawful Good
```
