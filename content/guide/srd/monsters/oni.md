---
title: Oni
type: monster
summary: 'Large Fiend, Lawful Evil. CR 7, AC 17, HP 119. Attacks: Claw +7, Nightmare Ray +5.'
---
### Traits
**Regeneration.** The oni regains 10 Hit Points at the start of each of its turns if it has at least 1 Hit Point.

### Actions
**Multiattack.** The oni makes two Claw or Nightmare Ray attacks. It can replace one attack with a use of Spellcasting.
**Claw.** Melee Attack Roll: +7, reach 10 ft. Hit: 10 (1d12 + 4) Slashing damage plus 9 (2d8) Necrotic damage.
**Nightmare Ray.** Ranged Attack Roll: +5, range 60 ft. Hit: 9 (2d6 + 2) Psychic damage, and the target has the Frightened condition until the start of the oni’s next turn.
**Shape-Shift.** The oni shape-shifts into a Small or Medium Humanoid or a Large Giant, or it returns to its true form. Other than its size, its game statistics are the same in each form. Any equipment it is wearing or carrying isn’t transformed.
**Spellcasting.** The oni casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 13):
**1/Day Each:** Charm Person (level 2 version), Darkness, Gaseous Form, Sleep

### Bonus Actions
**Invisibility.** The oni casts Invisibility on itself, requiring no spell components and using the same spellcasting ability as Spellcasting.

```yaml stats
abilities:
  str: {score: 19, mod: 4, save: 4}
  dex: {score: 11, mod: 0, save: 3}
  con: {score: 16, mod: 3, save: 6}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 12, mod: 1, save: 4}
  cha: {score: 15, mod: 2, save: 5}
ac: 17
initiative: 0
hp: 119
max_hp: 119
hp_dice: 14d10+42
speed: 30 ft., Fly 30 ft. (hover)
skills: Arcana +5, Deception +8, Perception +4
resistances: Cold
senses: Darkvision 60 ft.; Passive Perception 14
languages: Common, Giant
cr: 7
xp: 2900
proficiency: 3
attacks:
- name: Claw
  kind: melee
  bonus: 7
  damage:
  - {dice: 1d12+4, type: slashing}
  - {dice: 2d8, type: necrotic}
  reach: 10
- name: Nightmare Ray
  kind: ranged
  bonus: 5
  damage:
  - {dice: 2d6+2, type: psychic}
  range: [60, 60]
kind: Large Fiend, Lawful Evil
```
