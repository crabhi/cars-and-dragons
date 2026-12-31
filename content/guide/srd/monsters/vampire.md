---
title: Vampire
type: monster
summary: 'Medium or Small Undead, Lawful Evil. CR 13, AC 16, HP 195. Attacks: Grave Strike (Vampire Form Only) +9.'
---
### Traits
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the vampire fails a saving throw, it can choose to succeed instead.
**Misty Escape.** If the vampire drops to 0 Hit Points outside its resting place, the vampire uses Shape-Shift to become mist (no action required). If it can’t use Shape- Shift, it is destroyed. While it has 0 Hit Points in mist form, it can’t return to its vampire form, and it must reach its resting place within 2 hours or be destroyed. Once in its resting place, it returns to its vampire form and has the Paralyzed condition until it regains any Hit Points, and it regains 1 Hit Point after spending 1 hour there.
**Spider Climb.** The vampire can climb difficult surfaces, including along ceilings, without needing to make an ability check.
**Vampire Weakness.** The vampire has these weaknesses:
**Forbiddance.** The vampire can’t enter a residence without an invitation from an occupant.
**Running Water.** The vampire takes 20 Acid damage if it ends its turn in running water.
**Stake to the Heart.** If a weapon that deals Piercing damage is driven into the vampire’s heart while the vampire has the Incapacitated condition in its resting place, the vampire has the Paralyzed condition until the weapon is removed.
**Sunlight.** The vampire takes 20 Radiant damage if it starts its turn in sunlight. While in sunlight, it has Disadvantage on attack rolls and ability checks.

### Actions
**Multiattack (Vampire Form Only).** The vampire makes two Grave Strike attacks and uses Bite.
**Grave Strike (Vampire Form Only).** Melee Attack Roll: +9, reach 5 ft. Hit: 8 (1d8 + 4) Bludgeoning damage plus 7 (2d6) Necrotic damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 14) from one of two hands.
**Bite (Bat or Vampire Form Only).** Constitution Saving Throw: DC 17, one creature within 5 feet that is willing or that has the Grappled, Incapacitated, or Restrained condition. Failure: 6 (1d4 + 4) Piercing damage plus 13 (3d8) Necrotic damage. The target’s Hit Point maximum decreases by an amount equal to the Necrotic damage taken, and the vampire regains Hit Points equal to that amount. A Humanoid reduced to 0 Hit Points by this damage and then buried rises the following sunset as a
**Vampire Spawn** under the vampire’s control.

### Bonus Actions
**Charm (Recharge 5–6).** The vampire casts Charm Person, requiring no spell components and using Charisma as the spellcasting ability (spell save DC 17), and the duration is 24 hours. The Charmed target is a willing recipient of the vampire’s Bite, the damage of which doesn’t end the spell. When the spell ends, the target is unaware it was Charmed by the vampire.
**Shape-Shift.** If the vampire isn’t in sunlight or running water, it shape-shifts into a Tiny bat (Speed 5 ft., Fly Speed 30 ft.) or a Medium cloud of mist (Speed 5 ft., Fly Speed 20 ft. [hover]), or it returns to its vampire form. Anything it is wearing transforms with it. While in bat form, the vampire can’t speak. Its game statistics, other than its size and Speed, are unchanged. While in mist form, the vampire can’t take any actions, speak, or manipulate objects. It is weightless and can enter an enemy’s space and stop there. If air can pass through a space, the mist can do so, but it can’t pass through liquid. It has Resistance to all damage, except the damage it takes from sunlight.

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the vampire can expend a use to take one of the following actions. The vampire regains all expended uses at the start of each of its turns.
**Beguile.** The vampire casts Command, requiring no spell components and using Charisma as the spellcasting ability (spell save DC 17). The vampire can’t take this action again until the start of its next turn.
**Deathless Strike.** The vampire moves up to half its Speed, and it makes one Grave Strike attack.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 18, mod: 4, save: 9}
  con: {score: 18, mod: 4, save: 9}
  int: {score: 17, mod: 3, save: 3}
  wis: {score: 15, mod: 2, save: 7}
  cha: {score: 18, mod: 4, save: 9}
ac: 16
initiative: 14
hp: 195
max_hp: 195
hp_dice: 23d8+92
speed: 40 ft., Climb 40 ft.
skills: Perception +7, Stealth +9
resistances: Necrotic
senses: Darkvision 120 ft.; Passive Perception 17
languages: Common plus two other languages
cr: 13
xp: 10000
proficiency: 5
attacks:
- name: Grave Strike (Vampire Form Only)
  kind: melee
  bonus: 9
  damage:
  - {dice: 1d8+4, type: bludgeoning}
  - {dice: 2d6, type: necrotic}
  reach: 5
save_actions:
- name: Bite (Bat or Vampire Form Only)
  ability: con
  dc: 17
  damage:
  - {dice: 1d4+4, type: piercing}
  - {dice: 3d8, type: necrotic}
  half_on_save: false
kind: Medium or Small Undead, Lawful Evil
```
