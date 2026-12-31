---
title: Young Gold Dragon
type: monster
summary: 'Large Dragon (Metallic), Lawful Good. CR 10, AC 18, HP 178. Attacks: Rend +10.'
---
### Traits
**Amphibious.** The dragon can breathe air and water.

### Actions
**Multiattack.** The dragon makes three Rend attacks. It can replace one attack with a use of Weakening Breath.
**Rend.** Melee Attack Roll: +10, reach 10 ft. Hit: 17 (2d10 + 6) Slashing damage.
**Fire Breath (Recharge 5–6).** Dexterity Saving Throw: DC 17, each creature in a 30-foot Cone. Failure: 55 (10d10) Fire damage. Success: Half damage.
**Weakening Breath.** Strength Saving Throw: DC 17, each creature that isn’t currently affected by this breath in a 30-foot Cone. Failure: The target has Disadvantage on Strength-based D20 Tests and subtracts 3 (1d6) from its damage rolls. It repeats the save at the end of each of its turns, ending the effect on itself on a success. After 1 minute, it succeeds automatically.

```yaml stats
abilities:
  str: {score: 23, mod: 6, save: 6}
  dex: {score: 14, mod: 2, save: 6}
  con: {score: 21, mod: 5, save: 5}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 13, mod: 1, save: 5}
  cha: {score: 20, mod: 5, save: 5}
ac: 18
initiative: 6
hp: 178
max_hp: 178
hp_dice: 17d10+85
speed: 40 ft., Fly 80 ft., Swim 40 ft.
skills: Insight +5, Perception +9, Persuasion +9, Stealth +6
immunities: Fire
senses: Blindsight 30 ft., Darkvision 120 ft.; Passive Perception 19
languages: Common, Draconic
cr: 10
xp: 5900
proficiency: 4
attacks:
- name: Rend
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d10+6, type: slashing}
  reach: 10
save_actions:
- name: Fire Breath (Recharge 5–6)
  ability: dex
  dc: 17
  damage:
  - {dice: 10d10, type: fire}
  half_on_save: true
- name: Weakening Breath
  ability: str
  dc: 17
  damage: []
  half_on_save: false
kind: Large Dragon (Metallic), Lawful Good
```
