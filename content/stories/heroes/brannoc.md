---
title: Brannoc
type: character
summary: Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
---
Left the army after an order he refused. Sends most of his money to the family of a friend who followed it.

- **Second Wind**, twice per long rest: as a Bonus Action, regain 1d10 + 1 hit points.
- **Great Weapon Fighting**: treat a 1 or 2 on the greatsword's damage dice as a 3.
- **Graze**: when a greatsword attack misses, the target still takes 3 slashing damage.
- **Savage Attacker**: once per turn, roll the weapon's damage dice twice and use either result.
- **Resourceful**: starts each day with Heroic Inspiration, a re-roll of one die.
- Carries: chain mail, greatsword, 6 javelins, a dungeoneer's pack, 14 gold pieces.

## At level 2

`hp` and `max_hp` 20, `resources.action_surge` 1, and Second Wind now restores 1d10 + 2. Add what is below to `traits`.

- **Action Surge**, once per short or long rest: one more action on the same turn, but not to cast a spell.
- **Tactical Mind**: after a failed ability check, spend a Second Wind and add 1d10. If it still fails, the use is not spent.

```yaml stats
class: fighter
level: 1
species: human
ac: 16
hp: 12
max_hp: 12
speed: 30 ft.
proficiency: 2
abilities:
  str: {score: 17, mod: 3, save: 5}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 4}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 10, mod: 0, save: 0}
skills: {athletics: 5, intimidation: 2, perception: 3, insight: 3}
attacks:
- name: Greatsword
  kind: melee
  bonus: 5
  reach: 5
  damage:
  - {dice: 2d6+3, type: slashing}
- name: Javelin
  kind: melee or ranged
  bonus: 5
  reach: 5
  range: [30, 120]
  damage:
  - {dice: 1d6+3, type: piercing}
resources: {second_wind: 2, heroic_inspiration: 1}
gold: 14
conditions: []
traits:
- name: Great Weapon Fighting
  note: "A 1 or 2 on the greatsword's damage dice counts as a 3."
  effect: {lowest_die: 3, attack: Greatsword}
- name: Graze
  note: A greatsword attack that misses still deals 3 damage.
  effect: {damage_on_miss: 3, attack: Greatsword}
- name: Savage Attacker
  note: "Once per turn, roll the weapon's damage dice again and use either result."
  when: attack
  after: hit
- name: Second Wind
  note: "Bonus Action, regains 1d10 + 1 hit points. Uses are in resources."
  resource: second_wind
- name: Heroic Inspiration
  note: "Can re-roll one die right after the roll."
  resource: heroic_inspiration
  after: roll
```
