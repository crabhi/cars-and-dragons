---
title: Hynek Rous
type: npc
summary: Najatý vlkař, hlavní protivník. Okradl umírajícího vozku a jde umlčet dívku, která ho viděla.
---
Hubený, veselý, voní jalovcem. Každému hned vymyslí přezdívku a pak ho nenazve jinak.

**Chce** kožešiny, Kalinovy peníze a hlavně ticho. Kdyby se to provalilo, čeká ho provaz.

**Ví**, kde jsou sáně i mrtví, sám je přikryl chvojím. Ví, že s vlky chodí někdo v malých botách. U pasu nosí Tobiášův
měšec se značkou klasu a v něm 60 zlatých.

**Prozradí se**, když o mrtvých mluví moc přesně: „Ten s tou nohou se pořád ptal po dceři.“ Vhled SO 14, nebo bez hodu
pro toho, kdo viděl těla.

Na hrdiny je milý a chce je mít na lovu, dokud se neptají. Zahnaný do kouta nabídne polovinu měšce. Nebojuje na smrt,
ale lže až do konce. Uteče-li, vrátí se ve chvíli, kdy je sýpka bez hlídky.

Má schopnosti zvěda ([[guide:scout]]) s nejvyšším možným počtem životů. Za akci útočí dvakrát.

```yaml stats
ac: 13
hp: 27
max_hp: 27
speed: 30 ft.
cr: 0.5
xp: 100
skills: {nature: 4, perception: 5, stealth: 6, survival: 5}
abilities: {str: 11, dex: 14, con: 12, int: 11, wis: 13, cha: 11}
attacks:
- name: Shortsword
  kind: melee
  bonus: 4
  reach: 5
  damage:
  - {dice: 1d6+2, type: piercing}
- name: Longbow
  kind: ranged
  bonus: 4
  range: [150, 600]
  damage:
  - {dice: 1d8+2, type: piercing}
traits:
- name: Dva útoky
  note: Za akci útočí dvakrát.
- name: Není hrdina
  note: "Nebojuje na smrt. Zahnaný do kouta nabídne polovinu měšce, nebo uteče."
```
