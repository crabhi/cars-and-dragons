---
title: Rakshasa
type: monster
summary: 'Medium Fiend, Lawful Evil. CR 13, AC 17, HP 221. Attacks: Cursed Touch +10.'
---
### Traits
**Greater Magic Resistance.** The rakshasa automatically succeeds on saving throws against spells and other magical effects, and the attack rolls of spells automatically miss it. Without the rakshasa’s permission, no spell can observe the rakshasa remotely or detect its thoughts, creature type, or alignment.
**Fiendish Restoration.** If the rakshasa dies outside the Nine Hells, its body turns to ichor, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.

### Actions
**Multiattack.** The rakshasa makes three Cursed Touch attacks.
**Cursed Touch.** Melee Attack Roll: +10, reach 5 ft. Hit: 12 (2d6 + 5) Slashing damage plus 19 (3d12) Necrotic damage. If the target is a creature, it is cursed. While cursed, the target gains no benefit from finishing a Short or Long Rest.
**Baleful Command (Recharge 5–6).** Wisdom Saving Throw: DC 18, each enemy in a 30-foot Emanation originating from the rakshasa. Failure: 28 (8d6) Psychic damage, and the target has the Frightened and Incapacitated conditions until the start of the rakshasa’s next turn.
**Spellcasting.** The rakshasa casts one of the following spells, requiring no Material components and using Charisma as the spellcasting ability (spell save DC 18):
**At Will:** Detect Magic, Detect Thoughts, Disguise Self, Mage Hand, Minor Illusion
**1/Day Each:** Fly, Invisibility, Major Image, Plane Shift

```yaml stats
abilities:
  str: {score: 14, mod: 2, save: 2}
  dex: {score: 17, mod: 3, save: 3}
  con: {score: 18, mod: 4, save: 4}
  int: {score: 13, mod: 1, save: 1}
  wis: {score: 16, mod: 3, save: 3}
  cha: {score: 20, mod: 5, save: 5}
ac: 17
initiative: 8
hp: 221
max_hp: 221
hp_dice: 26d8+104
speed: 40 ft.
skills: Deception +10, Insight +8, Perception +8
vulnerabilities: Piercing damage from weapons wielded by creatures under the effect of a Bless spell
immunities: Charmed, Frightened
senses: Truesight 60 ft.; Passive Perception 18
languages: Common, Infernal
cr: 13
xp: 10000
proficiency: 5
attacks:
- name: Cursed Touch
  kind: melee
  bonus: 10
  damage:
  - {dice: 2d6+5, type: slashing}
  - {dice: 3d12, type: necrotic}
  reach: 5
save_actions:
- name: Baleful Command (Recharge 5–6)
  ability: wis
  dc: 18
  damage:
  - {dice: 8d6, type: psychic}
  half_on_save: false
kind: Medium Fiend, Lawful Evil
```
