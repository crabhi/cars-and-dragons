---
title: King Hareth
type: npc
summary: The buried king, awake for three hundred years and visible through the glass. Patient, exact, and owed an answer. Stats of a wight.
---
Lean and gray, with a crown too big for him now. Counts everything in winters. Straightens crooked things while he
talks.

**Wants** to be relieved, to hear his name, and to die under the open sky. He would rather not hurt anyone, but he
kept his word for three hundred years and will not be told that it did not count.

**Knows** the bargain by heart, the names of the three houses, and that the water runs only while he sits. Since the
term ended he gets up more often each day, and so the well sinks: he is on strike. **Does not know** that the deed was
hidden. He thinks they simply did not care.

**How to talk to him.** The glass swallows his voice. Outside he writes; inside he speaks slowly. Speak the name
*Hareth* and he must stop and hear you out. A lie about the oath ends the talk (Insight +1). He offers what is his:
the valley, and [[stories:glass-barrow/stillwater]].

**In a fight** two attacks each turn, or one attack and Life Drain, which lowers the target's maximum hit points until
a long rest. In sunlight he has Disadvantage on attacks and checks. Those he kills stay dead. Reference:
[[guide:wight]].

```yaml stats
abilities:
  str: {score: 15, mod: 2, save: 2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 10, mod: 0, save: 0}
  wis: {score: 13, mod: 1, save: 1}
  cha: {score: 15, mod: 2, save: 2}
ac: 14
initiative: 4
hp: 82
max_hp: 82
hp_dice: 11d8+33
speed: 30 ft.
skills: Perception +3, Stealth +4
resistances: Necrotic
immunities: Poison; Exhaustion, Poisoned
gear: Crown, rusted mail
senses: Darkvision 60 ft.; Passive Perception 13
languages: Common, in an old dialect
cr: 3
xp: 700
proficiency: 2
attacks:
- name: King's Sword
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d8+2, type: slashing}
  - {dice: 1d8, type: necrotic}
  reach: 5
- name: Thrown Cold
  kind: ranged
  bonus: 4
  damage:
  - {dice: 1d8+2, type: piercing}
  - {dice: 1d8, type: necrotic}
  range: [150, 600]
save_actions:
- name: Life Drain
  ability: con
  dc: 13
  damage:
  - {dice: 1d8+2, type: necrotic}
  half_on_save: false
kind: Medium Undead, Neutral
traits:
- name: Two attacks
  note: "Makes two attacks each turn, or one attack and Life Drain. See save_actions."
- name: Life Drain
  note: "A failed save also lowers the target's maximum hit points by the damage until a long rest."
- name: Sunlight Sensitivity
  note: Disadvantage on attacks and checks in sunlight.
  when: attack, check
- name: His name
  note: Whoever says Hareth makes him stop and listen.
```
