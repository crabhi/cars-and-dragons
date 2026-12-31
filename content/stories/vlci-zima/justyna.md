---
title: Justýna z Lhoty
type: npc
summary: Patnáctiletá dcera umrzlého vozky, kterou zachránili vlci. Ukrývá se v uhlířské chatě a chce zapálit sýpku s obilím.
---
V otcově příliš velkém plášti, dva prsty omrzlé. Mluví potichu a při řeči drží ruku ve vlčí srsti.

**Chce**, aby Jedlovec poznal, jaké to je. Pod tím chce domů, i s obilím.

**Ví**, že v bráně někdo stál, protože škvírou viděla světlo svíčky. Ví, že ráno přišel muž na sněžnicích. Myslela, že
otce zachrání. On mu vzal měšec a odešel. Poznala by ho podle hlasu.

**Přesvědčí ji**, když ji někdo vyslechne až do konce, když uslyší, že obilí živí i děti, nebo když jí někdo slíbí, že
to řekne nahlas před celou vesnicí. Vyhrožování ji zažene do lesa.

V boji se drží u Šedivky a střílí z praku. Na Rouse zaútočí, i kdyby neměla.

```yaml stats
ac: 12
hp: 7
max_hp: 7
speed: 30 ft.
skills: {stealth: 4, survival: 3}
abilities: {str: 9, dex: 14, con: 12, int: 11, wis: 13, cha: 12}
attacks:
- name: Sling
  kind: ranged
  bonus: 4
  range: [30, 120]
  damage:
  - {dice: 1d4+2, type: bludgeoning}
traits:
- name: Nenávist k Rousovi
  note: "Zaútočí na něj, i kdyby neměla. Jinak se drží u Šedivky."
```
