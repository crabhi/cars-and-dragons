---
title: Night Hag
type: monster
summary: 'Medium Fiend, Neutral Evil. CR 5, AC 17, HP 112. Attacks: Claw +7.'
---
### Traits
**Coven Magic.** While within 30 feet of at least two hag allies, the hag can cast one of the following spells, requiring no Material components, using the spell’s normal casting time, and using Intelligence as the spellcasting ability (spell save DC 14): Augury, Find Familiar, Identify, Locate Object, Scrying, or Unseen Servant. The hag must finish a Long Rest before using this trait to cast that spell again.
**Magic Resistance.** The hag has Advantage on saving throws against spells and other magical effects.
**Soul Bag.** The hag has a soul bag. While holding or carrying the bag, the hag can use its Nightmare Haunting action. The bag has AC 15, HP 20, and Resistance to all damage. The bag turns to dust if reduced to 0 Hit Points. If the bag is destroyed, any souls the bag is holding are released. The hag can create a new bag after 7 days.

### Actions
**Multiattack.** The hag makes two Claw attacks.
**Claw.** Melee Attack Roll: +7, reach 5 ft. Hit: 13 (2d8 + 4) Slashing damage.
Nightmare Haunting (1/Day; Requires Soul Bag). While on the Ethereal Plane, the hag casts Dream, using the same spellcasting ability as Spellcasting. Only the hag can serve as the spell’s messenger, and the target must be a creature the hag can see on the Material Plane. The spell fails and is wasted if the target is under the effect of the Protection from Evil and Good spell or within a Magic Circle spell.
If the target takes damage from the Dream spell, the target’s Hit Point maximum decreases by an amount equal to that damage. If the spell kills the target, its soul is trapped in the hag’s soul bag, and the target can’t be raised from the dead until its soul is released.
**Spellcasting.** The hag casts one of the following spells, requiring no Material components and using Intelligence as the spellcasting ability (spell save DC 14):
**At Will:** Detect Magic, Etherealness, Magic Missile (level 4 version)
**2/Day Each:** Phantasmal Killer, Plane Shift (self only)

### Bonus Actions
**Shape-Shift.** The hag shape-shifts into a Small or Medium Humanoid, or it returns to its true form. Other than its size, its game statistics are the same in each form. Any equipment it is wearing or carrying isn’t transformed.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 15, mod: 2, save: 2}
  con: {score: 16, mod: 3, save: 3}
  int: {score: 16, mod: 3, save: 3}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 16, mod: 3, save: 3}
ac: 17
initiative: 5
hp: 112
max_hp: 112
hp_dice: 15d8+45
speed: 30 ft.
skills: Deception +6, Insight +5, Perception +5, Stealth +5
resistances: Cold, Fire
immunities: Charmed
senses: Darkvision 120 ft.; Passive Perception 15
languages: Abyssal, Common, Infernal, Primordial
cr: 5
xp: 1800
proficiency: 3
attacks:
- name: Claw
  kind: melee
  bonus: 7
  damage:
  - {dice: 2d8+4, type: slashing}
  reach: 5
kind: Medium Fiend, Neutral Evil
```
