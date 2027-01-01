---
title: Ghazra
type: character
summary: Level 3 orc paladin of the Oath of Devotion with sword and shield. Former bailiff who takes every promise literally.
---
Used to collect debts for a city court, until one debtor turned out to be right. Writes promises down, including other
people's.

- **Defense** fighting style: +1 AC, already counted.
- **Lay on Hands**, 15 hit points per long rest: a Bonus Action heals by touch; 5 points end the Poisoned condition.
- **Divine Smite**: after a melee hit, a Bonus Action and a spell slot add 2d8 radiant damage, 3d8 against undead.
  Once per long rest without a slot: [[guide:divine-smite]].
- **Channel Divinity**, twice per long rest, one back on a short rest. **Sacred Weapon**, part of an attack: +2 to hit
  for 10 minutes and bright light. **Divine Sense**, a Bonus Action: knows where undead, fiends and celestials are
  within 60 feet.
- **Prepared spells**, 3 level 1 slots per long rest: [[guide:bless]], [[guide:cure-wounds]], [[guide:command]],
  [[guide:heroism]], [[guide:shield-of-faith]], [[guide:protection-from-evil-and-good]].
- **Weapon Mastery**: a longsword hit gives the target Disadvantage on its next attack (Sap); a javelin hit slows it
  by 10 feet (Slow). **Savage Attacker**: once per turn, roll the weapon's damage twice and use either.
- **Orc**: Darkvision 120 feet. **Relentless Endurance**, once per long rest: drop to 1 hit point instead of 0.
  **Adrenaline Rush**, twice per rest: Dash as a Bonus Action and gain 2 temporary hit points.
- Carries: chain mail (Disadvantage on Stealth), shield, longsword, 6 javelins, holy symbol, a priest's pack, spear,
  shortbow, 20 arrows, healer's kit, 23 gold pieces.

**Why here:** carries a court letter for the village: someone has asked who really owns this valley.

```yaml stats
class: paladin
level: 3
species: orc
ac: 19
hp: 28
max_hp: 28
speed: 30 ft.
proficiency: 2
spell_dc: 12
spell_attack: 4
abilities:
  str: {score: 17, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 8, mod: -1, save: -1}
  wis: {score: 12, mod: 1, save: 3}
  cha: {score: 14, mod: 2, save: 4}
skills: {athletics: 5, intimidation: 4, persuasion: 4, insight: 3}
attacks:
- name: Longsword
  kind: melee
  bonus: 5
  reach: 5
  damage:
  - {dice: 1d8+3, type: slashing}
  - {dice: 2d8, type: radiant, when: if casting Divine Smite; 3d8 against Fiends and Undead}
- name: Javelin
  kind: melee or ranged
  bonus: 5
  reach: 5
  range: [30, 120]
  damage:
  - {dice: 1d6+3, type: piercing}
- name: Shortbow
  kind: ranged
  bonus: 2
  range: [80, 320]
  damage:
  - {dice: 1d6, type: piercing}
resources: {slots_1: 3, lay_on_hands: 15, channel_divinity: 2, free_smite: 1, relentless_endurance: 1,
  adrenaline_rush: 2}
gold: 23
conditions: []
traits:
- name: Divine Smite
  note: "After a melee hit, a Bonus Action and a spell slot add 2d8 radiant damage, 3d8 against Fiends and Undead."
  when: melee
  after: hit
  ask: true
  resource: [free_smite, slots_1]
- name: Weapon Mastery
  note: "Longsword, the target has Disadvantage on its next attack. Javelin, its speed drops by 10 feet."
  when: attack
  after: hit
- name: Savage Attacker
  note: "Once per turn, roll the weapon's damage dice again and use either result."
  when: attack
  after: hit
- name: Lay on Hands
  note: "Bonus Action, heals by touch from the points in resources."
  resource: lay_on_hands
- name: Relentless Endurance
  note: "Once per long rest, stays at 1 when an attack would drop Ghazra to 0 hit points."
  resource: relentless_endurance
```
