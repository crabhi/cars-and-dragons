---
title: Prior Sunniva Orme
type: npc
summary: Leader of the Canons of the Clear Morning, who came to burn the king. Kind, tireless, and hiding what she read on the glass.
---
Sunburned nose, warm hands, up before everyone. Feeds the queue at the well from her own stores. Hums when she is
lying.

**Wants** the dead to rest, by fire if they must. Offers two [[guide:potions-of-healing]] and care for the wounded to
anyone who guards [[stories:glass-barrow/dawn-mirror]].

**Knows** what the king wrote, and that an oath was broken. **Hides** both, because the villagers might pity him.
**Has not admitted**, even to herself, that Orme on the deed is her own house. She does not know that burning him
stops the spring.

**Turns** when shown her name on [[stories:glass-barrow/deed]], or when she learns what the water costs. She will not
break a vow once she sees that it is hers. Then she asks to sit first.

**In a fight** she heals from behind a stone with Divine Aid (Bonus Action, 3 a day) and casts
[[guide:spirit-guardians]] when someone reaches the mirror. Never leaves her canons behind. Reference:
[[guide:priest]].

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 10, mod: 0, save: 0}
  con: {score: 12, mod: 1, save: 1}
  int: {score: 13, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 13, mod: 1, save: 1}
ac: 13
initiative: 0
hp: 38
max_hp: 38
hp_dice: 7d8+7
speed: 30 ft.
skills: Medicine +7, Perception +5, Religion +5
gear: Chain Shirt, Holy Symbol, Mace
senses: Passive Perception 15
languages: Common plus one other language
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Mace
  kind: melee
  bonus: 5
  damage:
  - {dice: 1d6+3, type: bludgeoning}
  - {dice: 2d4, type: radiant}
  reach: 5
- name: Radiant Flame
  kind: ranged
  bonus: 5
  damage:
  - {dice: 2d10, type: radiant}
  range: [60, 60]
kind: Medium or Small Humanoid (Cleric), Neutral
traits:
- name: Divine Aid
  note: "Bonus Action, heals someone, three times a day."
- name: Guards the mirror
  note: Casts spirit-guardians when someone reaches it.
```
