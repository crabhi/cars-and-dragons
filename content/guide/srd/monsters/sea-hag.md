---
title: Sea Hag
type: monster
summary: 'Medium Fey, Chaotic Evil. CR 2, AC 14, HP 52. Attacks: Claw +5.'
---
### Traits
**Amphibious.** The hag can breathe air and water.
**Coven Magic.** While within 30 feet of at least two hag allies, the hag can cast one of the following spells, requiring no Material components, using the spell’s normal casting time, and using Intelligence as the spellcasting ability (spell save DC 11): Augury, Find Familiar, Identify, Locate Object, Scrying, or Unseen Servant. The hag must finish a Long Rest before using this trait to cast that spell again.
**Vile Appearance.** Wisdom Saving Throw: DC 11, any Beast or Humanoid that starts its turn within 30 feet of the hag and can see the hag’s true form. Failure: The target has the Frightened condition until the start of its next turn. Success: The target is immune to this hag’s Vile Appearance for 24 hours.

### Actions
**Claw.** Melee Attack Roll: +5, reach 5 ft. Hit: 10 (2d6 + 3) Slashing damage.
**Death Glare (Recharge 5–6).** Wisdom Saving Throw: DC 11, one Frightened creature the hag can see within 30 feet. Failure: If the target has 20 Hit Points or fewer, it drops to 0 Hit Points. Otherwise, the target takes 13 (3d8) Psychic damage.
**Illusory Appearance.** The hag casts Disguise Self, using Constitution as the spellcasting ability (spell save DC 13). The spell’s duration is 24 hours.

```yaml stats
abilities:
  str: {score: 16, mod: 3, save: 3}
  dex: {score: 13, mod: 1, save: 1}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 12, mod: 1, save: 1}
  wis: {score: 12, mod: 1, save: 1}
  cha: {score: 13, mod: 1, save: 1}
ac: 14
initiative: 1
hp: 52
max_hp: 52
hp_dice: 7d8+21
speed: 30 ft., Swim 40 ft.
senses: Darkvision 60 ft.; Passive Perception 11
languages: Common, Giant, Primordial (Aquan)
cr: 2
xp: 450
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 5
  damage:
  - {dice: 2d6+3, type: slashing}
  reach: 5
save_actions:
- name: Vile Appearance
  ability: wis
  dc: 11
  damage: []
  half_on_save: false
- name: Death Glare (Recharge 5–6)
  ability: wis
  dc: 11
  damage:
  - {dice: 3d8, type: psychic}
  half_on_save: false
kind: Medium Fey, Chaotic Evil
```
