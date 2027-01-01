---
title: Lucan
type: character
summary: Level 3 tiefling bard of the College of Lore. Former choirboy who reads dead languages and can talk to anyone, living or not.
---
Left the temple choir because the old hymns kept changing in the retelling and nobody else minded. Corrects
gravestones.

- **Bardic Inspiration**, three times per long rest: a Bonus Action gives a friend a d6 to add to one failed roll
  within an hour. **Cutting Words** spends one as a Reaction to take a d6 off an enemy's successful attack or check,
  or its damage.
- **Cantrips**: [[guide:vicious-mockery]], [[guide:minor-illusion]], [[guide:guidance]], [[guide:sacred-flame]],
  [[guide:chill-touch]], [[guide:thaumaturgy]].
- **Prepared spells**, 4 level 1 and 2 level 2 slots per long rest: [[guide:healing-word]],
  [[guide:dissonant-whispers]], [[guide:faerie-fire]], [[guide:comprehend-languages]] (as a ritual, without a slot),
  [[guide:shatter]], [[guide:suggestion]].
- **Once per long rest without a slot**: [[guide:bless]] and [[guide:false-life]].
- **Expertise** in Persuasion and Insight. **Jack of All Trades**: +1 on checks with skills not listed.
- **Tiefling**: Darkvision 60 feet, resistance to necrotic damage.
- Carries: leather armor, 2 daggers, lute, holy symbol, prayer book, an entertainer's pack, 27 gold pieces.

**Why here:** collects versions of the Harry Heath rhyme, and this village is said to have the oldest.

```yaml stats
class: bard
level: 3
species: tiefling
ac: 13
hp: 21
max_hp: 21
speed: 30 ft.
proficiency: 2
spell_dc: 13
spell_attack: 5
resistances: Necrotic
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 14, mod: 2, save: 4}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 17, mod: 3, save: 5}
skills: {persuasion: 7, insight: 4, performance: 5, deception: 5, religion: 4, history: 4, investigation: 4,
  perception: 2}
attacks:
- name: Dagger
  kind: melee or ranged
  bonus: 4
  reach: 5
  range: [20, 60]
  damage:
  - {dice: 1d4+2, type: piercing}
- name: Chill Touch
  kind: melee
  bonus: 5
  reach: 5
  damage:
  - {dice: 1d10, type: necrotic}
resources: {slots_1: 4, slots_2: 2, bardic_inspiration: 3, free_bless: 1, free_false_life: 1}
gold: 27
conditions: []
traits:
- name: Bardic Inspiration
  note: "Bonus Action, a friend gets a d6 to add to one failed roll within an hour."
  resource: bardic_inspiration
- name: Cutting Words
  note: "Reaction, spends an inspiration to take a d6 off an enemy's successful attack or check, or its damage."
  after: hurt
  resource: bardic_inspiration
- name: Jack of All Trades
  note: "+1 on checks with skills not listed."
  when: check
```
