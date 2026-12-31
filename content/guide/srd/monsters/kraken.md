---
title: Kraken
type: monster
summary: 'Gargantuan Monstrosity (Titan), Chaotic Evil. CR 23, AC 18, HP 481. Attacks: Tentacle +17.'
---
### Traits
**Amphibious.** The kraken can breathe air and water.
**Legendary Resistance (4/Day, or 5/Day in Lair).** If the kraken fails a saving throw, it can choose to succeed instead.
**Siege Monster.** The kraken deals double damage to objects and structures.

### Actions
**Multiattack.** The kraken makes two Tentacle attacks and uses Fling, Lightning Strike, or Swallow.
**Tentacle.** Melee Attack Roll: +17, reach 30 ft. Hit: 24 (4d6 + 10) Bludgeoning damage. The target has the Grappled condition (escape DC 20) from one of ten tentacles, and it has the Restrained condition until the grapple ends.
**Fling.** The kraken throws a Large or smaller creature Grappled by it to a space it can see within 60 feet of itself that isn’t in the air. Dexterity Saving Throw: DC 25, the creature thrown and each creature in the destination space. Failure: 18 (4d8) Bludgeoning damage, and the target has the Prone condition. Success: Half damage only.
**Lightning Strike.** Dexterity Saving Throw: DC 23, one creature the kraken can see within 120 feet. Failure: 33 (6d10) Lightning damage. Success: Half damage.
**Swallow.** Dexterity Saving Throw: DC 25, one creature Grappled by the kraken (it can have up to four creatures swallowed at a time). Failure: 23 (3d8 + 10) Piercing damage. If the target is Large or smaller, it is swallowed and no longer Grappled. A swallowed creature has the Restrained condition, has Total Cover against attacks and other effects outside the kraken, and takes 24 (7d6) Acid damage at the start of each of its turns. If the kraken takes 50 damage or more on a single turn from a creature inside it, the kraken must succeed on a DC 25 Constitution saving throw at the end of that turn or regurgitate all swallowed creatures, each of which falls in a space within 10 feet of the kraken with the Prone condition. If the kraken dies, any swallowed creature no longer has the Restrained condition and can escape from the corpse using 15 feet of movement, exiting Prone.

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the kraken can expend a use to take one of the following actions. The kraken regains all expended uses at the start of each of its turns.
**Storm Bolt.** The kraken uses Lightning Strike.
**Toxic Ink.** Constitution Saving Throw: DC 23, each creature in a 15-foot Emanation originating from the kraken while it is underwater. Failure: The target has the Blinded and Poisoned conditions until the end of the kraken’s next turn. The kraken then moves up to its Speed. Failure or Success: The kraken can’t take this action again until the start of its next turn.

```yaml stats
abilities:
  str: {score: 30, mod: 10, save: 17}
  dex: {score: 11, mod: 0, save: 7}
  con: {score: 26, mod: 8, save: 15}
  int: {score: 22, mod: 6, save: 6}
  wis: {score: 18, mod: 4, save: 11}
  cha: {score: 20, mod: 5, save: 5}
ac: 18
initiative: 14
hp: 481
max_hp: 481
hp_dice: 26d20+208
speed: 30 ft., Swim 120 ft.
skills: History +13, Perception +11
immunities: Cold, Lightning; Frightened, Grappled, Paralyzed, Restrained
senses: Truesight 120 ft.; Passive Perception 21
languages: Understands Abyssal, Celestial, Infernal, and Primordial but can’t speak; telepathy 120 ft.
cr: 23
xp: 50000
proficiency: 7
attacks:
- name: Tentacle
  kind: melee
  bonus: 17
  damage:
  - {dice: 4d6+10, type: bludgeoning}
  reach: 30
save_actions:
- name: Lightning Strike
  ability: dex
  dc: 23
  damage:
  - {dice: 6d10, type: lightning}
  half_on_save: true
- name: Swallow
  ability: dex
  dc: 25
  damage:
  - {dice: 3d8+10, type: piercing}
  - {dice: 7d6, type: acid}
  half_on_save: false
- name: Toxic Ink
  ability: con
  dc: 23
  damage: []
  half_on_save: false
kind: Gargantuan Monstrosity (Titan), Chaotic Evil
```
