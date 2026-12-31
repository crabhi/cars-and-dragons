---
title: Tilly
type: character
summary: Level 1 halfling rogue with a shortsword and bow. Cheerful burglar who is always hungry.
---
Never steals from anyone poorer than herself, and keeps a list of the people she means to pay back.

- **Sneak Attack**, once per turn: 1d6 extra damage with Advantage, or when a friend is within 5 feet of the target.
- **Luck**: re-roll a natural 1 on a d20 roll.
- **Brave**: Advantage against being Frightened. Can move through the space of larger creatures.
- **Thieves' tools**: +5 to pick locks and disarm traps, with Advantage when Sleight of Hand also applies.
- Carries: leather armor, 2 daggers, shortsword, shortbow, 20 arrows, thieves' tools, a burglar's pack, 8 gold pieces.

## At level 2

`hp` and `max_hp` 17. Add what is below to `traits`.

- **Cunning Action**: every turn, Dash, Disengage or Hide as a Bonus Action. An attack from hiding has Advantage, and so
  Sneak Attack too.

```yaml stats
class: rogue
level: 1
species: halfling
ac: 14
hp: 10
max_hp: 10
speed: 30 ft.
proficiency: 2
abilities:
  str: {score: 8, mod: -1, save: -1}
  dex: {score: 17, mod: 3, save: 5}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 14, mod: 2, save: 4}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 10, mod: 0, save: 0}
skills: {stealth: 7, sleight of hand: 7, acrobatics: 5, perception: 3, investigation: 4, deception: 2}
attacks:
- name: Shortsword
  kind: melee
  bonus: 5
  reach: 5
  damage:
  - {dice: 1d6+3, type: piercing}
  - {dice: 1d6, type: piercing, when: 'if the attack roll had Advantage, or a friend is within 5 feet
      of the target'}
- name: Shortbow
  kind: ranged
  bonus: 5
  range: [80, 320]
  damage:
  - {dice: 1d6+3, type: piercing}
  - {dice: 1d6, type: piercing, when: 'if the attack roll had Advantage, or a friend is within 5 feet
      of the target'}
gold: 8
conditions: []
traits:
- name: Luck
  note: "A natural 1 on a d20 is re-rolled, and the new roll counts."
  after: roll
- name: Sneak Attack
  note: "1d6 more, once per turn, with Advantage or a friend within 5 feet of the target."
  when: attack
- name: Brave
  note: Advantage on saves against being Frightened.
  when: wis
```
