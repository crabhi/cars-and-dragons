---
title: Sphinx of Lore
type: monster
summary: 'Large Celestial, Lawful Neutral. CR 11, AC 17, HP 170. Attacks: Claw +8.'
---
### Traits
**Inscrutable.** No magic can observe the sphinx remotely or detect its thoughts without its permission. Wisdom (Insight) checks made to ascertain its intentions or sincerity are made with Disadvantage.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the sphinx fails a saving throw, it can choose to succeed instead.

### Actions
**Multiattack.** The sphinx makes three Claw attacks.
**Claw.** Melee Attack Roll: +8, reach 5 ft. Hit: 14 (3d6 + 4) Slashing damage.
**Mind-Rending Roar (Recharge 5–6).** Wisdom Saving Throw: DC 16, each enemy in a 300-foot Emanation originating from the sphinx. Failure: 35 (10d6) Psychic damage, and the target has the Incapacitated condition until the start of the sphinx’s next turn.
**Spellcasting.** The sphinx casts one of the following spells, requiring no Material components and using Intelligence as the spellcasting ability (spell save DC 16):
**At Will:** Detect Magic, Identify, Mage Hand, Minor Illusion, Prestidigitation
**1/Day Each:** Dispel Magic, Legend Lore, Locate Object, Plane Shift, Remove Curse, Tongues

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the sphinx can expend a use to take one of the following actions. The sphinx regains all expended uses at the start of each of its turns.
**Arcane Prowl.** The sphinx can teleport up to 30 feet to an unoccupied space it can see, and it makes one Claw attack.
**Weight of Years.** Constitution Saving Throw: DC 16, one creature the sphinx can see within 120 feet. Failure: The target gains 1 Exhaustion level. While the target has any Exhaustion levels, it appears 3d10 years older. Failure or Success: The sphinx can’t take this action again until the start of its next turn.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 18, mod: 4, save: 4}
  wis: {score: 18, mod: 4, save: 4}
  cha: {score: 18, mod: 4, save: 4}
ac: 17
initiative: 10
hp: 170
max_hp: 170
hp_dice: 20d10+60
speed: 40 ft., Fly 60 ft.
skills: Arcana +12, History +12, Perception +8, Religion +12
resistances: Necrotic, Radiant
immunities: Psychic; Charmed, Frightened
senses: Truesight 120 ft.; Passive Perception 18
languages: Celestial, Common
cr: 11
xp: 7200
proficiency: 4
attacks:
- name: Claw
  kind: melee
  bonus: 8
  damage:
  - {dice: 3d6+4, type: slashing}
  reach: 5
save_actions:
- name: Mind-Rending Roar (Recharge 5–6)
  ability: wis
  dc: 16
  damage:
  - {dice: 10d6, type: psychic}
  half_on_save: false
- name: Weight of Years
  ability: con
  dc: 16
  damage: []
  half_on_save: false
kind: Large Celestial, Lawful Neutral
```
