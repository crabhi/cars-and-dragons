---
title: Lich
type: monster
summary: 'Medium Undead (Wizard), Neutral Evil. CR 21, AC 20, HP 315. Attacks: Eldritch Burst +12, Paralyzing Touch +12.'
---
### Traits
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the lich fails a saving throw, it can choose to succeed instead.
**Spirit Jar.** If destroyed, the lich reforms in 1d10 days if it has a spirit jar, reviving with all its Hit Points. The new body appears in an unoccupied space within the lich’s lair.

### Actions
**Multiattack.** The lich makes three attacks, using Eldritch Burst or Paralyzing Touch in any combination.
**Eldritch Burst.** Melee or Ranged Attack Roll: +12, reach 5 ft. or range 120 ft. Hit: 31 (4d12 + 5) Force damage.
**Paralyzing Touch.** Melee Attack Roll: +12, reach 5 ft. Hit: 15 (3d6 + 5) Cold damage, and the target has the Paralyzed condition until the start of the lich’s next turn.
**Spellcasting.** The lich casts one of the following spells, using Intelligence as the spellcasting ability (spell save DC 20):
**At Will:** Detect Magic, Detect Thoughts, Dispel Magic, Fireball (level 5 version), Invisibility, Lightning Bolt (level 5 version), Mage Hand, Prestidigitation
**2/Day Each:** Animate Dead, Dimension Door, Plane Shift
**1/Day Each:** Chain Lightning, Finger of Death, Power Word Kill, Scrying

### Reactions
**Protective Magic.** The lich casts Counterspell or Shield in response to the spell’s trigger, using the same spellcasting ability as Spellcasting.

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the lich can expend a use to take one of the following actions. The lich regains all expended uses at the start of each of its turns.
**Deathly Teleport.** The lich teleports up to 60 feet to an unoccupied space it can see, and each creature within 10 feet of the space it left takes 11 (2d10) Necrotic damage.
**Disrupt Life.** Constitution Saving Throw: DC 20, each creature that isn’t an Undead in a 20-foot Emanation originating from the lich. Failure: 31 (9d6) Necrotic damage. Success: Half damage. Failure or Success: The lich can’t take this action again until the start of its next turn.
**Frightening Gaze.** The lich casts Fear, using the same spellcasting ability as Spellcasting. The lich can’t take this action again until the start of its next turn.

```yaml stats
abilities:
  str: {score: 11, mod: 0, save: 0}
  dex: {score: 16, mod: 3, save: 10}
  con: {score: 16, mod: 3, save: 10}
  int: {score: 21, mod: 5, save: 12}
  wis: {score: 14, mod: 2, save: 9}
  cha: {score: 16, mod: 3, save: 3}
ac: 20
initiative: 17
hp: 315
max_hp: 315
hp_dice: 42d8+126
speed: 30 ft.
skills: Arcana +19, History +12, Insight +9, Perception +9
resistances: Cold, Lightning
immunities: Necrotic, Poison; Charmed, Exhaustion, Frightened, Paralyzed, Poisoned
gear: Component Pouch
senses: Truesight 120 ft.; Passive Perception 19
languages: All
cr: 21
xp: 33000
proficiency: 7
attacks:
- name: Eldritch Burst
  kind: melee or ranged
  bonus: 12
  damage:
  - {dice: 4d12+5, type: force}
  reach: 5
  range: [120, 120]
- name: Paralyzing Touch
  kind: melee
  bonus: 12
  damage:
  - {dice: 3d6+5, type: cold}
  reach: 5
save_actions:
- name: Disrupt Life
  ability: con
  dc: 20
  damage:
  - {dice: 9d6, type: necrotic}
  half_on_save: true
kind: Medium Undead (Wizard), Neutral Evil
```
