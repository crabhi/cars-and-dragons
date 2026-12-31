---
title: Adult White Dragon
type: monster
summary: 'Huge Dragon (Chromatic), Chaotic Evil. CR 13, AC 18, HP 200. Attacks: Rend +11.'
---
### Traits
**Ice Walk.** The dragon can move across and climb icy surfaces without needing to make an ability check. Additionally, Difficult Terrain composed of ice or snow doesn’t cost it extra movement.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks.
**Rend.** Melee Attack Roll: +11, reach 10 ft. Hit: 13 (2d6 + 6) Slashing damage plus 4 (1d8) Cold damage.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 19, each creature in a 60-foot Cone. Failure: 54 (12d8) Cold damage. Success: Half damage.

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Freezing Burst.** Constitution Saving Throw: DC 14, each creature in a 30-foot-radius Sphere centered on a point the dragon can see within 120 feet. Failure: 7 (2d6) Cold damage, and the target’s Speed is 0 until the end of the target’s next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Frightful Presence.** The dragon casts Fear, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 14). The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 22, mod: 6, save: 6}
  dex: {score: 10, mod: 0, save: 5}
  con: {score: 22, mod: 6, save: 6}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 12, mod: 1, save: 6}
  cha: {score: 12, mod: 1, save: 1}
ac: 18
initiative: 10
hp: 200
max_hp: 200
hp_dice: 16d12+96
speed: 40 ft., Burrow 30 ft., Fly 80 ft., Swim 40 ft.
skills: Perception +11, Stealth +5
immunities: Cold
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 21
languages: Common, Draconic
cr: 13
xp: 10000
proficiency: 5
attacks:
- name: Rend
  kind: melee
  bonus: 11
  damage:
  - {dice: 2d6+6, type: slashing}
  - {dice: 1d8, type: cold}
  reach: 10
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 19
  damage:
  - {dice: 12d8, type: cold}
  half_on_save: true
- name: Freezing Burst
  ability: con
  dc: 14
  damage:
  - {dice: 2d6, type: cold}
  half_on_save: false
kind: Huge Dragon (Chromatic), Chaotic Evil
```
