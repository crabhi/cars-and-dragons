---
title: Sister Ilse
type: character
summary: Level 1 dwarf cleric with a mace and healing magic. Stubborn healer who argues with her god.
---
Talks to her god aloud, mostly to complain. Has never lost a patient and is afraid of the first.

- **Cantrips**: [[guide:sacred-flame]], [[guide:guidance]], [[guide:light]].
- **Prepared spells**, 2 level 1 slots per long rest: [[guide:bless]], [[guide:cure-wounds]], [[guide:healing-word]],
  [[guide:guiding-bolt]].
- **Dwarf**: Darkvision 120 feet, resistance to poison damage, Advantage against being Poisoned.
- Carries: chain shirt, shield, mace, holy symbol, a priest's pack, 7 gold pieces.

## At level 2

`hp` and `max_hp` 19, `resources.slots_1` 3, `resources.channel_divinity` 2.

- **Channel Divinity**, twice per long rest, one use back after a short rest. *Divine Spark*, up to 30 feet: heal 1d8 + 3 hit
  points, or deal as much damage (Constitution save, DC 13, for half). *Turn Undead* makes the dead flee.
- A fifth prepared spell. Let the player choose, or suggest [[guide:shield-of-faith]].

```yaml stats
class: cleric
level: 1
species: dwarf
ac: 15
hp: 11
max_hp: 11
speed: 30 ft.
proficiency: 2
spell_dc: 13
spell_attack: 5
resistances: Poison
abilities:
  str: {score: 13, mod: 1, save: 1}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 17, mod: 3, save: 5}
  cha: {score: 13, mod: 1, save: 3}
skills: {insight: 5, religion: 1, medicine: 5, persuasion: 3}
attacks:
- name: Mace
  kind: melee
  bonus: 3
  reach: 5
  damage:
  - {dice: 1d6+1, type: bludgeoning}
resources: {slots_1: 2}
gold: 7
conditions: []
traits:
- name: Dwarven Resilience
  note: Advantage on saves against being Poisoned.
  when: con
```
