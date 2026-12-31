---
title: Corvin Sharrow
type: npc
summary: Rival beekeeper who set up the theft and wants to sell the dragon hatchling. Smooth, helpful and always the first to offer sympathy.
---
Thin, well brushed, smokes a cherry pipe. Says "what a shame" and means the opposite.

**Wants** the prize, and then the 200 gold pieces that a collector in the city pays for a live hatchling.

**Hides** a rat cage in his cart and a letter from the collector in his coat. He told the kobolds when the tent would be
empty, and will say that they are lying little beasts.

**When caught out** he offers to share the money. If that fails he fights badly, then runs for his cart. Shamed in front of
the whole fair, he gives up.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 10, mod: 0, save: 0}
ac: 12
initiative: 1
hp: 11
max_hp: 11
hp_dice: 2d8+2
speed: 30 ft.
gear: Leather Armor, Light Crossbow, Scimitar
senses: Passive Perception 10
languages: Common, Thieves’ Cant
cr: 0.125
xp: 25
proficiency: 2
attacks:
- name: Scimitar
  kind: melee
  bonus: 3
  damage:
  - {dice: 1d6+1, type: slashing}
  reach: 5
- name: Light Crossbow
  kind: ranged
  bonus: 3
  damage:
  - {dice: 1d8+1, type: piercing}
  range: [80, 320]
kind: Medium or Small Humanoid, Neutral
traits:
- name: Coward
  note: "Offers to share the money, then runs for his cart."
```
