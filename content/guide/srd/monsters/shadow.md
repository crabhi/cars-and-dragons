---
title: Shadow
type: monster
summary: 'Medium Undead, Chaotic Evil. CR 1/2, AC 12, HP 27. Attacks: Draining Swipe +4.'
---
### Traits
**Amorphous.** The shadow can move through a space as narrow as 1 inch without expending extra movement to do so.
**Sunlight Weakness.** While in sunlight, the shadow has Disadvantage on D20 Tests.

### Actions
**Draining Swipe.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Necrotic damage, and the target’s Strength score decreases by 1d4. The target dies if this reduces that score to 0. If a Humanoid is slain by this attack, a
**Shadow** rises from the corpse 1d4 hours later.

### Bonus Actions
**Shadow Stealth.** While in Dim Light or Darkness, the shadow takes the Hide action.

```yaml stats
abilities:
  str: {score: 6, mod: -2, save: -2}
  dex: {score: 14, mod: 2, save: 2}
  con: {score: 13, mod: 1, save: 1}
  int: {score: 6, mod: -2, save: -2}
  wis: {score: 10, mod: 0, save: 0}
  cha: {score: 8, mod: -1, save: -1}
ac: 12
initiative: 2
hp: 27
max_hp: 27
hp_dice: 5d8+5
speed: 40 ft.
skills: Stealth +6
vulnerabilities: Radiant
resistances: Acid, Cold, Fire, Lightning, Thunder
immunities: Necrotic, Poison; Exhaustion, Frightened, Grappled, Paralyzed, Petrified, Poisoned, Prone, Restrained, Unconscious
senses: Darkvision 60 ft.; Passive Perception 10
languages: None
cr: 0.5
xp: 100
proficiency: 2
attacks:
- name: Draining Swipe
  kind: melee
  bonus: 4
  damage:
  - {dice: 1d6+2, type: necrotic}
  reach: 5
kind: Medium Undead, Chaotic Evil
```
