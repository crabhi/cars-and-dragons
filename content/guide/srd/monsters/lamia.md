---
title: Lamia
type: monster
summary: 'Large Fiend, Chaotic Evil. CR 4, AC 13, HP 97. Attacks: Claw +5.'
---
### Actions
**Multiattack.** The lamia makes two Claw attacks. It can replace one attack with a use of Corrupting Touch.
**Claw.** Melee Attack Roll: +5, reach 5 ft. Hit: 7 (1d8 + 3) Slashing damage plus 7 (2d6) Psychic damage.
**Corrupting Touch.** Wisdom Saving Throw: DC 13, one creature the lamia can see within 5 feet. Failure: 13 (3d8) Psychic damage, and the target is cursed for 1 hour. Until the curse ends, the target has the Charmed and Poisoned conditions.
**Spellcasting.** The lamia casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 13):
**At Will:** Disguise Self (can appear as a Large or Medium biped), Minor Illusion
**1/Day Each:** Geas, Major Image, Scrying

### Bonus Actions
**Leap.** The lamia jumps up to 30 feet by spending 10 feet of movement.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 2}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 15, mod: 2, save: 2}
  cha: {score: 16, mod: 3, save: 3}
ac: 13
initiative: 1
hp: 97
max_hp: 97
hp_dice: 13d10+26
speed: 40 ft.
skills: Deception +7, Insight +4, Stealth +5
senses: Darkvision 60 ft.; Passive Perception 12
languages: Abyssal, Common
cr: 4
xp: 1100
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d8+3, type: slashing}
  - {dice: 2d6, type: psychic}
  reach: 5
save_actions:
- name: Corrupting Touch
  ability: wis
  dc: 13
  damage:
  - {dice: 3d8, type: psychic}
  half_on_save: false
kind: Large Fiend, Chaotic Evil
```
