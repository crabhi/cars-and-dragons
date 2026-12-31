---
title: Šedivka
type: npc
summary: Stará vůdkyně smečky u Jedlovce. Neloví lidi, hlídá mrtvé a vrací vesnici jejich věci. Bojuje, jen když musí.
---
Obrovská, šedá, s jedním uchem natrženým. Nikdy nezavrčí první. Když jí někdo lže, otočí se k němu zády.

**Chce** světlo nad branou a mrtvé v zemi. Do té doby bude nosit k bráně jejich věci, jednu po druhé.

**Ví**, kde leží sáně, kde spí dívka a jak je cítit muž, který nechal jejího otce zmrznout.

Nemluví, ale rozumí víc než obyčejné zvíře. Kdo použije [[guide:speak-with-animals]], uslyší krátké věty: „Klepali.
Nikdo. Zhaslo.“ Kdo jí podá věc po mrtvých, toho dovede, kam potřebuje.

Vychází z [[guide:dire-wolf]]. Má výhodu k útoku, když vedle cíle stojí jiný vlk, a koho kousne, toho povalí. Couvne,
jakmile má 11 životů nebo méně. Zabijí-li ji hrdinové, smečka se rozuteče a Justýna jim to neodpustí.

```yaml stats
ac: 14
hp: 22
max_hp: 22
speed: 50 ft.
cr: 1
xp: 200
skills: {perception: 5, stealth: 4}
abilities: {str: 17, dex: 15, con: 15, int: 3, wis: 12, cha: 7}
attacks:
- name: Bite
  kind: melee
  bonus: 5
  reach: 5
  damage:
  - {dice: 1d10+3, type: piercing}
traits:
- name: Taktika smečky
  note: "Má výhodu k útoku, když vedle cíle stojí jiný vlk."
  when: attack
- name: Povalení
  note: "Koho kousne, ten je prone."
  when: attack
  after: hit
- name: Couvne
  note: "Jakmile má 11 životů nebo méně, ustoupí."
```
