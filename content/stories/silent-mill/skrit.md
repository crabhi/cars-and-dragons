---
title: Skrit
type: npc
summary: Leader of a small goblin band in the reeds by Alder Ford. Tired, proud, and protecting the missing boy.
---
Wears a colander as a helmet. Speaks Common in short, very formal sentences learned from a book of manners.

**Wants** winter food, a place where nobody shoots at them, and an apology.

**Knows** the dead walk at night, that they came out of the mill, and that they stop at running water. The goblins have
moved camp across a stream because of it.

Will bargain with anyone who puts their weapon down first. If attacked, orders a retreat and takes Pip along, because
leaving him to the dead would be shameful.

```yaml stats
ac: 15
hp: 10
max_hp: 10
speed: 30 ft.
skills: {stealth: 6}
abilities: {str: 8, dex: 15, con: 10, int: 10, wis: 12, cha: 13}
attacks:
- name: Scimitar
  kind: melee
  bonus: 4
  reach: 5
  damage:
  - {dice: 1d6+2, type: slashing}
- name: Shortbow
  kind: ranged
  bonus: 4
  range: [80, 320]
  damage:
  - {dice: 1d6+2, type: piercing}
traits:
- name: Slippery
  note: Disengages or hides as a Bonus Action.
- name: Responsible
  note: Orders a retreat when attacked and takes Pip along.
```
