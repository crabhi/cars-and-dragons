---
title: Fenn
type: character
summary: Level 1 elf wizard with a spellbook. Curious, takes notes on everything and trusts books over people.
---
Was thrown out of an academy for reading the wrong shelf. Writes down what everyone says, which makes people nervous.

- **Cantrips**: [[guide:fire-bolt]], [[guide:mage-hand]], [[guide:prestidigitation]], [[guide:minor-illusion]].
- **Prepared spells**, 2 level 1 slots per long rest: [[guide:magic-missile]], [[guide:sleep]], [[guide:shield]],
  [[guide:mage-armor]]. As rituals, without a slot: [[guide:detect-magic]].
- **Arcane Recovery**, once per day: regain one level 1 slot on a short rest.
- **Elf**: Darkvision 60 feet, Advantage against being Charmed, needs only four hours of rest.
- Carries: quarterstaff, spellbook, robe, a scholar's pack, 8 gold pieces.

## At level 2

`hp` and `max_hp` 14, `resources.slots_1` 3, `skills.investigation` 7.

- **Scholar**: double proficiency in Investigation.
- Two new spells in the book. Let the player choose, or suggest [[guide:thunderwave]] and [[guide:alarm]].

```yaml stats
class: wizard
level: 1
species: elf
ac: 12
hp: 8
max_hp: 8
speed: 30 ft.
proficiency: 2
spell_dc: 13
spell_attack: 5
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 17, mod: 3, save: 5}
  wis: {score: 12, mod: 1, save: 3}
  cha: {score: 10, mod: 0, save: 0}
skills: {arcana: 5, history: 5, investigation: 5, insight: 3, perception: 3}
attacks:
- name: Quarterstaff
  kind: melee
  bonus: 1
  reach: 5
  damage:
  - {dice: 1d6-1, type: bludgeoning}
resources: {slots_1: 2, arcane_recovery: 1}
gold: 8
conditions: []
traits:
- name: Shield
  note: "Reaction and a spell slot when hit, +5 AC until Fenn's next turn, even against that hit. See guide:shield."
  after: hurt
- name: Fey Ancestry
  note: Advantage on saves against being Charmed.
  when: wis
```
