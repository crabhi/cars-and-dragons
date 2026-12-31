---
title: Ancient White Dragon
type: monster
summary: 'Gargantuan Dragon (Chromatic), Chaotic Evil. CR 20, AC 20, HP 333. Attacks: Rend +14.'
---
### Traits
**Ice Walk.** The dragon can move across and climb icy surfaces without needing to make an ability check. Additionally, Difficult Terrain composed of ice or snow doesn’t cost it extra movement.
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the dragon fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The dragon makes three Rend attacks.
**Rend.** Melee Attack Roll: +14, reach 15 ft. Hit: 17 (2d8 + 8) Slashing damage plus 7 (2d6) Cold damage.
**Cold Breath (Recharge 5–6).** Constitution Saving Throw: DC 22, each creature in a 90-foot Cone. Failure: 63 (14d8) Cold damage. Success: Half damage.

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the dragon can expend a use to take one of the following actions. The dragon regains all expended uses at the start of each of its turns.
**Freezing Burst.** Constitution Saving Throw: DC 20, each creature in a 30-foot-radius Sphere centered on a point the dragon can see within 120 feet. Failure: 14 (4d6) Cold damage, and the target’s Speed is 0 until the end of the target’s next turn. Failure or Success: The dragon can’t take this action again until the start of its next turn.
**Frightful Presence.** The dragon casts Fear, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 18). The dragon can’t take this action again until the start of its next turn.
**Pounce.** The dragon moves up to half its Speed, and it makes one Rend attack.

```yaml stats
abilities:
  str: {score: 26, mod: 8, save: 8}
  dex: {score: 10, mod: 0, save: 6}
  con: {score: 26, mod: 8, save: 8}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 13, mod: 1, save: 7}
  cha: {score: 18, mod: 4, save: 4}
ac: 20
initiative: 12
hp: 333
max_hp: 333
hp_dice: 18d20+144
speed: 40 ft., Burrow 40 ft., Fly 80 ft., Swim 40 ft.
skills: Perception +13, Stealth +6
immunities: Cold
senses: Blindsight 60 ft., Darkvision 120 ft.; Passive Perception 23
languages: Common, Draconic
cr: 20
xp: 25000
proficiency: 6
attacks:
- name: Rend
  kind: melee
  bonus: 14
  damage:
  - {dice: 2d8+8, type: slashing}
  - {dice: 2d6, type: cold}
  reach: 15
save_actions:
- name: Cold Breath (Recharge 5–6)
  ability: con
  dc: 22
  damage:
  - {dice: 14d8, type: cold}
  half_on_save: true
- name: Freezing Burst
  ability: con
  dc: 20
  damage:
  - {dice: 4d6, type: cold}
  half_on_save: false
kind: Gargantuan Dragon (Chromatic), Chaotic Evil
```
