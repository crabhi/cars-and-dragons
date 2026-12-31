---
title: Vendelín Kos
type: npc
summary: Pašerák a zloděj, který nechává v hospodě strašit, aby měl sklep pro sebe. Veselý chlapík, dokud vyhrává.
---
Zlatý zub, kostkovaná vesta, každého poplácává po rameni. Podvádí v kostkách, i když hraje o nic.

**Chce** mít sklep ještě tři dny, než si pro zboží přijede kupec. Pak zmizí.

**Nabídne** hrdinům 30 zlatých, když budou tvrdit, že strašidlo je pravé. Vsadí se s nimi o cokoli, hlavně v kostky.

**V boji** se drží vzadu a křičí na ostatní. Když je zle, běží do tajné chodby. Synovce Matěje má svým způsobem rád a kvůli němu
se vzdá. Opravdového ducha ještě neviděl a na strašidla nevěří. To se dá použít.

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
- name: Schovává se
  note: "Drží se vzadu, a když je zle, běží do tajné chodby."
- name: Synovec
  note: Kvůli Matějovi se vzdá.
```
