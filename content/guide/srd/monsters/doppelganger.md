---
title: Doppelganger
type: monster
summary: 'Medium Monstrosity, Neutral. CR 3, AC 14, HP 52. Attacks: Slam +6.'
---
### Actions
**Multiattack.** The doppelganger makes two Slam attacks and uses Unsettling Visage if available.
**Slam.** Melee Attack Roll: +6 (with Advantage during the first round of each combat), reach 5 ft. Hit: 11 (2d6 + 4) Bludgeoning damage.
**Read Thoughts.** The doppelganger casts Detect Thoughts, requiring no spell components and using Charisma as the spellcasting ability (spell save DC 12).
**Unsettling Visage (Recharge 6).** Wisdom Saving Throw: DC 12, each creature in a 15-foot Emanation originating from the doppelganger that can see the doppelganger. Failure: The target has the Frightened condition and repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.

### Bonus Actions
**Shape-Shift.** The doppelganger shape-shifts into a Medium or Small Humanoid, or it returns to its true form. Its game statistics, other than its size, are the same in each form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 18, mod: 4, save: 4}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 11, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 14, mod: 2, save: 2}
ac: 14
initiative: 4
hp: 52
max_hp: 52
hp_dice: 8d8+16
speed: 30 ft.
skills: Deception +6, Insight +3
immunities: Charmed
senses: Darkvision 60 ft.; Passive Perception 11
languages: Common plus three other languages
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Slam
  kind: melee
  bonus: 6
  damage:
  - {dice: 2d6+4, type: bludgeoning}
  reach: 5
save_actions:
- name: Unsettling Visage (Recharge 6)
  ability: wis
  dc: 12
  damage: []
  half_on_save: false
kind: Medium Monstrosity, Neutral
```
