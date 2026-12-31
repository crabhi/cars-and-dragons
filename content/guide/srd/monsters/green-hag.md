---
title: Green Hag
type: monster
summary: 'Medium Fey, Neutral Evil. CR 3, AC 17, HP 82. Attacks: Claw +6.'
---
### Traits
**Amphibious.** The hag can breathe air and water.
**Coven Magic.** While within 30 feet of at least two hag allies, the hag can cast one of the following spells, requiring no Material components, using the spell’s normal casting time, and using Intelligence as the spellcasting ability (spell save DC 11): Augury, Find Familiar, Identify, Locate Object, Scrying, or Unseen Servant. The hag must finish a Long Rest before using this trait to cast that spell again.
**Mimicry.** The hag can mimic animal sounds and humanoid voices. A creature that hears the sounds can tell they are imitations only with a successful DC 14 Wisdom (Insight) check.

### Actions
**Multiattack.** The hag makes two Claw attacks.
**Claw.** Melee Attack Roll: +6, reach 5 ft. Hit: 8 (1d8 + 4) Slashing damage plus 3 (1d6) Poison damage.
**Spellcasting.** The hag casts one of the following spells, requiring no Material components and using Wisdom as the spellcasting ability (spell save DC 12, +4 to hit with spell attacks):
**At Will:** Dancing Lights, Disguise Self (24-hour duration), Invisibility (self only, and the hag leaves no tracks while Invisible), Minor Illusion, Ray of Sickness (level 3 version)

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 12, mod: 1, save: 1}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 13, mod: 1, save: 1}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 14, mod: 2, save: 2}
ac: 17
initiative: 1
hp: 82
max_hp: 82
hp_dice: 11d8+33
speed: 30 ft., Swim 30 ft.
skills: Arcana +5, Deception +4, Perception +4, Stealth +3
senses: Darkvision 60 ft.; Passive Perception 14
languages: Common, Elvish, Sylvan
cr: 3
xp: 700
proficiency: 2
attacks:
- name: Claw
  kind: melee
  bonus: 6
  damage:
  - {dice: 1d8+4, type: slashing}
  - {dice: 1d6, type: poison}
  reach: 5
kind: Medium Fey, Neutral Evil
```
