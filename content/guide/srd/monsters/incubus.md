---
title: Incubus
type: monster
summary: 'Medium Fiend, Neutral Evil. CR 4, AC 15, HP 66. Attacks: Restless Touch +7.'
---
### Traits
**Succubus Form.** When the incubus finishes a Long Rest, it can shape-shift into a Succubus, using that stat block instead of this one. Any equipment it is wearing or carrying isn’t transformed.

### Actions
**Multiattack.** The incubus makes two Restless Touch attacks.
**Restless Touch.** Melee Attack Roll: +7, reach 5 ft. Hit: 15 (3d6 + 5) Psychic damage, and the target is
cursed for 24 hours or until the incubus dies. Until the curse ends, the target gains no benefit from finishing Short Rests.
**Spellcasting.** The incubus casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 15):
**At Will:** Disguise Self, Etherealness
**1/Day Each:** Dream, Hypnotic Pattern

### Bonus Actions
**Nightmare (Recharge 6).** Wisdom Saving Throw: DC 15, one creature the incubus can see within 60 feet. Failure: If the target has 20 Hit Points or fewer, it has the Unconscious condition for 1 hour, until it takes damage, or until a creature within 5 feet of it takes an action to wake it. Otherwise, the target takes 18 (4d8) Psychic damage.

```yaml stats
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 15, mod: 2, save: 2}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 20, mod: 5, save: 5}
ac: 15
initiative: 3
hp: 66
max_hp: 66
hp_dice: 12d8+12
speed: 30 ft., Fly 60 ft.
skills: Deception +9, Insight +5, Perception +5, Persuasion +9, Stealth +7
resistances: Cold, Fire, Poison, Psychic
senses: Darkvision 60 ft.; Passive Perception 15
languages: Abyssal, Common, Infernal; telepathy 60 ft.
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Restless Touch
  kind: melee
  bonus: 7
  damage:
  - {dice: 3d6+5, type: psychic}
  reach: 5
save_actions:
- name: Nightmare (Recharge 6)
  ability: wis
  dc: 15
  damage:
  - {dice: 4d8, type: psychic}
  half_on_save: false
kind: Medium Fiend, Neutral Evil
```
