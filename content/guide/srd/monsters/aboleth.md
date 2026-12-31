---
title: Aboleth
type: monster
summary: 'Large Aberration, Lawful Evil. CR 10, AC 17, HP 150. Attacks: Tentacle +9.'
---
### Traits
**Amphibious.** The aboleth can breathe air and water.
**Eldritch Restoration.** If destroyed, the aboleth gains a new body in 5d10 days, reviving with all its Hit Points in the Far Realm or another location chosen by the GM.
**Legendary Resistance (3/Day, or 4/Day in Lair).** If the aboleth fails a saving throw, it can choose to succeed instead.
**Mucus Cloud.** While underwater, the aboleth is surrounded by mucus. Constitution Saving Throw: DC 14, each creature in a 5-foot Emanation originating from the aboleth at the end of the aboleth’s turn. Failure: The target is cursed. Until the curse ends, the target’s skin becomes slimy, the target can breathe air and water, and it can’t regain Hit Points unless it is underwater. While the cursed creature is outside a body of water, the creature takes 6 (1d12) Acid damage at the end of every 10 minutes unless moisture is applied to its skin before those minutes have passed.
**Probing Telepathy.** If a creature the aboleth can see communicates telepathically with the aboleth, the aboleth learns the creature’s greatest desires.

### Actions
**Multiattack.** The aboleth makes two Tentacle attacks and uses either Consume Memories or Dominate Mind if available.
**Tentacle.** Melee Attack Roll: +9, reach 15 ft. Hit: 12 (2d6 + 5) Bludgeoning damage. If the target is a Large or smaller creature, it has the Grappled condition (escape DC 14) from one of four tentacles.
**Consume Memories.** Intelligence Saving Throw: DC 16, one creature within 30 feet that is Charmed or Grappled by the aboleth. Failure: 10 (3d6) Psychic damage. Success: Half damage. Failure or Success: The aboleth gains the target’s memories if the target is a Humanoid and is reduced to 0 Hit Points by this action.
**Dominate Mind (2/Day).** Wisdom Saving Throw: DC 16, one creature the aboleth can see within 30 feet. Failure: The target has the Charmed condition until the aboleth dies or is on a different plane of existence from the target. While Charmed, the target acts as an ally to the aboleth and is under its control while within 60 feet of it. In addition, the aboleth and the target can communicate telepathically with each other over any distance. The target repeats the save whenever it takes damage as well as after every 24 hours it spends at least 1 mile away from the aboleth, ending the effect on itself on a success.

### Legendary Actions
Legendary Action Uses: 3 (4 in Lair). Immediately after another creature’s turn, the aboleth can expend a use to take one of the following actions. The aboleth regains all expended uses at the start of each of its turns.
**Lash.** The aboleth makes one Tentacle attack.
**Psychic Drain.** If the aboleth has at least one creature Charmed or Grappled, it uses Consume Memories and regains 5 (1d10) Hit Points.

```yaml stats
abilities:
  str: {score: 21, mod: 5, save: 5}
  dex: {score: 9, mod: -1, save: 3}
  con: {score: 15, mod: 2, save: 6}
  int: {score: 18, mod: 4, save: 8}
  wis: {score: 15, mod: 2, save: 6}
  cha: {score: 18, mod: 4, save: 4}
ac: 17
initiative: 7
hp: 150
max_hp: 150
hp_dice: 20d10+40
speed: 10 ft., Swim 40 ft.
skills: History +12, Perception +10
senses: Darkvision 120 ft.; Passive Perception 20
languages: Deep Speech; telepathy 120 ft.
cr: 10
xp: 5900
proficiency: 4
attacks:
- name: Tentacle
  kind: melee
  bonus: 9
  damage:
  - {dice: 2d6+5, type: bludgeoning}
  reach: 15
save_actions:
- name: Consume Memories
  ability: int
  dc: 16
  damage:
  - {dice: 3d6, type: psychic}
  half_on_save: true
- name: Dominate Mind (2/Day)
  ability: wis
  dc: 16
  damage: []
  half_on_save: false
kind: Large Aberration, Lawful Evil
```
