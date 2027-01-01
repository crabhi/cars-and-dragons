---
title: Captain Dorrick
type: npc
summary: Leader of Isaura's hired soldiers, with a very loud pistol. A professional who has counted the days and the exits.
---
Small, neat, polishes one lens of his spectacles; the other is empty. Calls everybody "colleague".

**Wants** to be paid, to lose nobody, and to own [[stories:glass-barrow/stillwater]], which Isaura has not been told
about.

**Knows** the thin panes of the halls from two days of measuring, that thunder and loud cracks break them, and that
something in there bows to people who put down their weapons. He thinks that is funny and will not try it.

**Turns** for 150 gold pieces, for the sword, or when two of his people are down. He keeps a bought promise to the
hour.

**In a fight** he makes two attacks each turn and parries (+2 AC against one melee hit, a Reaction). Shoots the glass
beside people, not only the people. Keeps his back to the hole he came in through. Reference:
[[guide:bandit-captain]].

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 4}
  dex: {score: 16, mod: 3, save: 5}
  con: {score: 14, mod: 2, save: 2}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 11, mod: 0, save: 2}
  cha: {score: 14, mod: 2, save: 2}
ac: 15
initiative: 3
hp: 52
max_hp: 52
hp_dice: 8d8+16
speed: 30 ft.
skills: Athletics +4, Deception +4
gear: Pistol, Scimitar, Studded Leather Armor
senses: Passive Perception 10
languages: Common, Thieves’ Cant
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Scimitar
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: slashing}
  reach: 5
- name: Pistol
  kind: ranged
  bonus: 5
  damage:
  - {dice: 1d10+3, type: piercing}
  range: [30, 90]
kind: Medium or Small Humanoid, Neutral
traits:
- name: Two attacks
  note: "Makes two attacks each turn, and shoots the glass beside people too."
- name: Parry
  note: "Reaction, +2 AC against one melee hit."
  after: hurt
- name: Counts his people
  note: Can be bought once two of them are down.
```
