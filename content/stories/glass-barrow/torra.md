---
title: Torra
type: character
summary: Level 3 goliath barbarian with a maul. Former quarry worker who breaks things for a living and hates broken promises.
---
Stood by when a quarry owner cheated thirty families, and has not stood by since. Knocks on every wall out of habit.

- **Rage**, three times per long rest, one back on a short rest: a Bonus Action. Half damage from bludgeoning,
  piercing and slashing, +2 damage with Strength attacks, Advantage on Strength checks and saves.
- **Reckless Attack**: Advantage on Strength attacks this turn, and enemies have Advantage in return. While raging,
  **Frenzy** adds 2d6 to the first hit of the turn.
- **Weapon Mastery**: the maul can knock a target prone (Topple, DC 13 Constitution); a handaxe hit gives Advantage on
  the next attack against the target (Vex).
- **Stone's Endurance**, twice per long rest: as a Reaction, reduce damage taken by 1d12 + 2.
- **Danger Sense**: Advantage on Dexterity saves. **Savage Attacker**: once per turn, roll the weapon's damage twice
  and use either.
- **Primal Knowledge**: while raging, uses Strength for Acrobatics, Intimidation, Perception, Stealth and Survival.
- Carries: maul, 4 handaxes, an explorer's pack, spear, shortbow, 20 arrows, healer's kit, 49 gold pieces. No armor
  needed.

**Why here:** hired to say how thick the glass is. The maul does double damage to it.

```yaml stats
class: barbarian
level: 3
species: goliath
ac: 13
hp: 32
max_hp: 32
speed: 35 ft.
proficiency: 2
abilities:
  str: {score: 17, mod: 3, save: 5}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 15, mod: 2, save: 4}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 8, mod: -1, save: -1}
skills: {athletics: 5, intimidation: 1, perception: 3, survival: 3, nature: 2}
attacks:
- name: Maul
  kind: melee
  bonus: 5
  reach: 5
  damage:
  - {dice: 2d6+3, type: bludgeoning}
  - {dice: '2', type: bludgeoning, when: while raging}
  - {dice: 2d6, type: bludgeoning, when: 'while raging and attacking recklessly, first hit of the turn'}
- name: Handaxe
  kind: melee or ranged
  bonus: 5
  reach: 5
  range: [20, 60]
  damage:
  - {dice: 1d6+3, type: slashing}
  - {dice: '2', type: slashing, when: while raging}
  - {dice: 2d6, type: slashing, when: 'while raging and attacking recklessly, first hit of the turn'}
- name: Shortbow
  kind: ranged
  bonus: 3
  range: [80, 320]
  damage:
  - {dice: 1d6+1, type: piercing}
resources: {rage: 3, stones_endurance: 2}
gold: 49
conditions: []
traits:
- name: Rage
  note: "Bonus Action, uses in resources. Half damage from weapons, +2 damage with Strength attacks, Advantage on Strength checks and saves. Lasts as the condition raging."
  resource: rage
- name: Resistance while raging
  note: Half damage from weapons, counted by roll_action.
  effect: {resist: 'bludgeoning, piercing, slashing', while: raging}
- name: Reckless Attack
  note: Can have Advantage on Strength attacks this turn; attacks against Torra then have it too. Add the condition "reckless until her next turn".
  when: attack
- name: Savage Attacker
  note: "Once per turn, roll the weapon's damage dice again and use either result."
  when: attack
  after: hit
- name: Weapon Mastery
  note: "Maul, DC 13 Constitution save or the target is prone. Handaxe, Advantage on the next attack against the target."
  when: attack
  after: hit
- name: Danger Sense
  note: Advantage on Dexterity saves.
  when: dex
- name: "Stone's Endurance"
  note: "Reaction, reduces damage taken by 1d12 + 2. Uses are in resources."
  after: hurt
  resource: stones_endurance
```
