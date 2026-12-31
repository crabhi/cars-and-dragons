---
title: Erinyes
type: monster
summary: 'Medium Fiend (Devil), Lawful Evil. CR 12, AC 18, HP 178. Attacks: Withering Sword +8.'
---
### Traits
**Diabolical Restoration.** If the erinyes dies outside the Nine Hells, its body disappears in sulfurous smoke, and it gains a new body instantly, reviving with all its Hit Points somewhere in the Nine Hells.
**Magic Resistance.** The erinyes has Advantage on saving throws against spells and other magical effects.
**Magic Rope.** The erinyes has a magic rope. While bearing it, the erinyes can use the Entangling Rope action. The rope has AC 20, HP 90, and Immunity to Poison and Psychic damage. The rope turns to dust if reduced to 0 Hit Points, if it is 5+ feet away from the erinyes for 1 hour or more, or if the erinyes dies. If the rope is damaged or destroyed, the erinyes can fully restore it when finishing a Short or Long Rest.

### Actions
**Multiattack.** The erinyes makes three Withering Sword attacks and can use Entangling Rope.
**Withering Sword.** Melee Attack Roll: +8, reach 5 ft. Hit: 13 (2d8 + 4) Slashing damage plus 11 (2d10) Necrotic damage.
**Entangling Rope (Requires Magic Rope).** Strength Saving Throw: DC 16, one creature the erinyes can see within 120 feet. Failure: 14 (4d6) Force damage, and the target has the Restrained condition until the rope is destroyed, the erinyes uses a Bonus Action to release the target, or the erinyes uses Entangling Rope again.

### Reactions
**Parry.** Trigger: The erinyes is hit by a melee attack roll while holding a weapon. Response: The erinyes adds 4 to its AC against that attack, possibly causing it to miss.

```yaml stats
abilities:
  str: {score: 18, mod: 4, save: 4}
  dex: {score: 16, mod: 3, save: 7}
  con: {score: 18, mod: 4, save: 8}
  int: {score: 14, mod: 2, save: 2}
  wis: {score: 14, mod: 2, save: 2}
  cha: {score: 18, mod: 4, save: 8}
ac: 18
initiative: 7
hp: 178
max_hp: 178
hp_dice: 21d8+84
speed: 30 ft., Fly 60 ft.
skills: Perception +6, Persuasion +8
resistances: Cold
immunities: Fire, Poison; Poisoned
senses: Truesight 120 ft.; Passive Perception 16
languages: Infernal; telepathy 120 ft.
cr: 12
xp: 8400
proficiency: 4
attacks:
- name: Withering Sword
  kind: melee
  bonus: 8
  damage:
  - {dice: 2d8+4, type: slashing}
  - {dice: 2d10, type: necrotic}
  reach: 5
save_actions:
- name: Entangling Rope (Requires Magic Rope)
  ability: str
  dc: 16
  damage:
  - {dice: 4d6, type: force}
  half_on_save: false
kind: Medium Fiend (Devil), Lawful Evil
```
