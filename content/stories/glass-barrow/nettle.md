---
title: Nettle
type: character
summary: Level 3 gnome druid of the Circle of the Land. Small, blunt and curious, and steps through glass as if it were not there.
---
Keeps a map of every spring within a week's walk, with notes on their moods. Trusts badgers, then children, then
nobody.

- **Cantrips**: [[guide:shillelagh]], [[guide:starry-wisp]], [[guide:spare-the-dying]], [[guide:shocking-grasp]],
  [[guide:minor-illusion]], [[guide:mage-hand]], [[guide:prestidigitation]].
- **Prepared spells**, 4 level 1 and 2 level 2 slots per long rest: [[guide:healing-word]], [[guide:entangle]],
  [[guide:thunderwave]], [[guide:goodberry]], [[guide:moonbeam]], [[guide:spike-growth]].
- **From the circle** (temperate land; can change on a long rest): [[guide:misty-step]], [[guide:sleep]].
- **Without a slot**: [[guide:speak-with-animals]] twice and [[guide:magic-missile]] once per long rest.
- **Wild Shape**, twice per long rest, one back on a short rest: a Bonus Action, up to 1 hour, 3 temporary hit points.
  Forms: [[guide:wolf]], [[guide:riding-horse]], [[guide:spider]], [[guide:rat]]. Or spend a use on **Land's Aid**:
  within 60 feet, 2d6 necrotic damage to enemies in a 10-foot radius (DC 13 Constitution, half on a success), and one
  friend there regains 2d6 hit points. Or on **Wild Companion**: [[guide:find-familiar]].
- **Gnome**: Darkvision 60 feet, Advantage on Intelligence, Wisdom and Charisma saves.
- Carries: leather armor, shield, quarterstaff, sickle, herbalism kit, an explorer's pack, 17 gold pieces.

**Why here:** followed a dying stream uphill.

```yaml stats
class: druid
level: 3
species: gnome
ac: 14
hp: 24
max_hp: 24
speed: 30 ft.
proficiency: 2
spell_dc: 13
spell_attack: 5
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 14, mod: 2, save: 4}
  wis: {score: 17, mod: 3, save: 5}
  cha: {score: 10, mod: 0, save: 0}
skills: {arcana: 7, nature: 7, history: 4, perception: 5}
attacks:
- name: Quarterstaff with Shillelagh
  kind: melee
  bonus: 5
  reach: 5
  damage:
  - {dice: 1d8+3, type: force}
- name: Quarterstaff
  kind: melee
  bonus: 1
  reach: 5
  damage:
  - {dice: 1d6-1, type: bludgeoning}
- name: Starry Wisp
  kind: ranged
  bonus: 5
  range: [60, 60]
  damage:
  - {dice: 1d8, type: radiant}
resources: {slots_1: 4, slots_2: 2, wild_shape: 2, free_speak_with_animals: 2, free_magic_missile: 1}
gold: 17
conditions: []
traits:
- name: Gnomish Cunning
  note: "Advantage on Intelligence, Wisdom and Charisma saves."
  when: int, wis, cha
- name: Wild Shape
  note: "Bonus Action, uses in resources."
  resource: wild_shape
```
