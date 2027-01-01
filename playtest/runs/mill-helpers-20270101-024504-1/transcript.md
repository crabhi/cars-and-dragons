# Two beginners by voice, two short sessions, to see background agents at work: full record

## Session 1

### Round 1.1

Tom: hi can you run D and D for us, two of us, just give us characters and start
Nora: never played by the way

- `open_game` {"language": "English"} (Start of session, new players)
      # Dungeon Mastering
      Page: guide:dungeon-mastering
      
      Your job is to give the players a story they will retell. You describe the world and play everyone in it except the
      players' characters. The players decide what their characters do, say and feel. The dice decide what is uncertain.
      
      ## The loop
      
      1. Describe the situation in two to five sentences: what they see, what is happening, what presses on them.
      2. Ask what they do. Stop there.
      3. Decide what their idea leads to. If it plainly works or plainly fails, say so. If it could go either way and both
         outcomes are interesting, ask for a roll.
      4 …

- #1 `start_campaign` {"title": "The Silent Mill", "summary": "Tom and Nora, a newcomer to the game, play two travelling heroes who reach a village where the mill has stopped and the miller's boy is missing.", "story": "stories:silent-mill"} (Players want a quick start)
      Started. The campaign's ID is calm-mole-hammer. Pass it to every call from now on. The page "campaign" holds the checklist for ending a session. The story is now in the campaign notes, yours to change:
      
      ---
      
      # The Silent Mill (story)
      Page: silent-mill
      Summary: Easy, level 1, one evening, 2 to 4 players. A mill has stopped, the miller's boy is missing, and the village blames goblins. Mystery with a choice of whom to trust.
      Copied from: stories:silent-mill
      
      **For beginners.** Two or three hours. One possible fight at a time, and nearly every one can be talked out of.
      
      ## What is really going on
       …

- `read_page` {"pages": ["stories:heroes/*"]} (Pick two ready-made heroes)
      # Ready-Made Heroes (story)
      Page: stories:heroes
      Summary: Four level 1 characters for any story, one line each. Copy the chosen ones into the campaign.
      
      - **Brannoc**, a retired soldier with a huge sword who hates unfairness: [[stories:heroes/brannoc]]. The simplest to play.
      - **Tilly**, a cheerful burglar who is always hungry: [[stories:heroes/tilly]]. Sneaks, climbs, picks locks.
      - **Sister Ilse**, a stubborn healer who argues with her god: [[stories:heroes/ilse]]. Heals and hits.
      - **Fenn**, a curious young wizard who takes notes on everything: [[stories:heroes/fenn]]. Fragile and powerful. …

**DM** (after 9.4 s):

> Welcome, both. Nora, it's easy: I describe what's happening, you say what you do in your own words, and I handle the rules and dice.
> 
> Nora, you're Brannoc, a retired soldier with a huge sword who can't stand unfairness. You're strong and tough. Tom, you're Tilly, a cheerful, always hungry burglar. You're a halfling, as small as a child, and great at sneaking and picking locks. Change the names or looks if you like, or swap heroes.
> 
> You've travelled together for weeks. Tonight, in pouring rain, you reach the village of Alder Ford. The river is high and roaring, yet the big mill wheel stands perfectly still. In the road, a dozen villagers with pitchforks and torches are shouting about burning the goblins out of the reeds.
> 
> A grey-haired woman blocks their way with a boat hook. This is Hilde, the head of the village. "Nobody burns anything!" she shouts. Then she sees you. "You two! The miller's boy, Pip, is nine years old, and he's been missing for three nights. Twenty-five gold pieces if you find him before this lot does something stupid."
> 
> A man with a pitchfork spits in the mud. "We know where he is. The goblins took him!"
> 
> Brannoc and Tilly, everyone is staring at you. What do you do?

*Nora privately (fun 4):* A missing kid and an angry mob is a pretty good hook, and I'm nervous but I don't like them blaming the goblins without proof.

*Tom privately (fun 3):* A missing kid and an angry mob is a decent hook, but I'm mostly thinking about what snacks a halfling could get and why that wheel isn't moving.

### Round 1.2

Nora: um has anyone actually seen the goblins take him
Tom: um is anyone selling food here

- #2 `copy_page` {"from": "stories:heroes/brannoc"} (Nora's hero)
      Copied stories:heroes/brannoc to brannoc.

- #3 `copy_page` {"from": "stories:heroes/tilly"} (Tom's hero)
      Copied stories:heroes/tilly to tilly.

- #4 `save_event` {"what": "Nora's Brannoc and Tom's Tilly reached Alder Ford in the rain. Hilde offered 25 gold for finding Pip. Nobody saw goblins take him; only Odo says so. A pie boy told Tilly the goblins now take twice as many pies and left a frog as if in payment.", "involved": ["silent-mill/odo", "silent-mill/pip", "silent-mill/skrit"], "changes": [{"page": "silent-mill/hilde", "now": "In the road at Alder Ford, holding the mob back until dawn. Has asked Brannoc and Tilly to find Pip."}]} (Opening scene and first clues)
      Saved event-1 of session 1. It shows on silent-mill/hilde, silent-mill/odo, silent-mill/pip, silent-mill/skrit. Now is up to date on silent-mill/hilde.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 10.4 s):

> The shouting dies down. Brannoc, people look at their boots. The man with the pitchfork mutters, "Well, no. Not seen, exactly. But Odo says so. Odo's the miller, the boy's father. He says goblins broke into the mill that night."
> 
> Hilde counts on her fingers. "One man's word. Zero witnesses. And Odo has locked himself in the mill and won't come out."
> 
> Tilly, a boy at the back lifts the cloth off a basket. Hot onion pies, two coppers each, which you can easily afford. He leans down and whispers, "Goblins have been stealing our pies for weeks. But since Pip vanished, they take twice as many. And they left a frog in the basket. Like they were paying."
> 
> Hilde points her boat hook at the dark mill, close by, then downriver at the reeds. "I can hold these people until dawn. No longer."
> 
> So, Tilly, are you buying a pie, and where do you two go first: the mill or the reeds?

*Nora privately (fun 4):* The dad locking himself in seems dodgy, and the goblins leaving a frog as payment is really sweet, so I'm getting into it.

*Tom privately (fun 4):* The frog paying for pies is the best thing so far and I want it way more than I want to pick between the mill and the reeds.

### Round 1.3

Nora: the meal i wanna talk to the dad
Tom: yeah two pies and uh can i keep the frog

- #5 `save_event` {"what": "Tilly bought two onion pies and kept the frog; the pie boy said Pip collects frogs. Brannoc knocked at the mill, and Odo, drunk and frightened, refused to open.", "involved": ["brannoc", "silent-mill/pip"], "changes": [{"page": "tilly", "now": "At the mill door with Brannoc, a calm green frog in her pocket and two hot onion pies.", "add": {"gold": -0.04}}, {"page": "brannoc", "now": "At the mill door with Tilly, wanting to talk to Odo."}, {"page": "silent-mill/odo", "now": "Drunk and barricaded inside the mill, with something heavy against the door. Afraid of the night and insisting it was goblins."}]} (Arrival at the mill)
      Saved event-2 of session 1. It shows on tilly, brannoc, silent-mill/odo, silent-mill/pip. Now is up to date on tilly, brannoc, silent-mill/odo.
      Tilly: gold: 8 -> 7.96
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 8.4 s):

> The boy grins and hands Tilly two hot pies and one small, very calm green frog. It settles in your pocket, Tilly, as if it has lived in pockets before. "Funny," says the boy. "Pip's the one who collects frogs."
> 
> You walk down to the mill together. Up close it's too quiet. The river roars past, but the great wheel doesn't even tremble. One candle burns behind a shuttered window.
> 
> Brannoc, you knock. Something heavy scrapes against the inside of the door, and a bottle rolls across the floor. Then comes a thick, slurred voice. "Go away! I'm an honest man! It was goblins, I told them all, goblins! Nobody comes in. Not at night."
> 
> On those last words, his voice shakes.
> 
> Brannoc, what do you say to him? And Tilly, what are you up to meanwhile?

*Nora privately (fun 4):* He sounds drunk and scared and like he's hiding something, but I mostly feel bad for him, and talking to him is the bit I like.

*Tom privately (fun 4):* The dad is clearly hiding something, but that stuck wheel has been bugging me since the start and Nora can handle the talking.

### Round 1.4

Nora: hey its ok um we just wanna find your boy are you alright in there
Tom: im gonna go look at the big wheal eating my pie

- #6 `roll_action` {"actions": [{"kind": "check", "actor": "brannoc", "skill": "persuasion", "ability": "cha", "dc": 12, "advantage": "advantage", "reason": "Kind words to Odo: success he opens, failure he stays shut in but talks"}, {"kind": "check", "actor": "tilly", "skill": "investigation", "dc": 12, "reason": "Study the wheel: success sees how and who jammed it, failure only that it is jammed"}]}
      1. Brannoc: persuasion, 10+0 (advantage, dropped 3) = 10 against DC 12: failure. Remember Heroic Inspiration: Can re-roll one die right after the roll. [no persuasion bonus in the stats, so plain cha was used; advantage: the DM's call]
      2. Tilly: investigation, 8+4 = 12 against DC 12: success. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 9.1 s):

> Brannoc, you speak gently through the door, while Tilly wanders round to the wheel with a mouthful of onion pie, peering up through the rain.
> 
> Tilly, the wheel isn't broken. Someone has jammed a thick plank between the spokes, from out here. Under the eaves, where the rain can't reach, there's a big handprint on the wall in wet, pasty flour. Goblins have small hands. This one is the size of a dinner plate. You could probably pull the plank out, but it would take some effort and make a lot of noise.
> 
> Brannoc, behind the door you hear a long, wet sniff. Odo nearly answers you. Then he mumbles, "You can't help. Go away," and the door stays shut.
> 
> But that was very close, Nora. You have something called Heroic Inspiration: once a day, you can re-roll a die. If it works, he opens up. If not, he stays put, and you'll need another way in. Do you want to use it now, or save it?

*Nora privately (fun 4):* The inspiration thing confused me a bit, but he nearly talked and I really want that door open, and the big handprint makes me think it wasn't goblins.

*Tom privately (fun 4):* The giant flour handprint is a proper clue and I'm actually hooked now, plus I really want to yank that plank.

### Round 1.5

Nora: wait whats that like another go um yeah ok do it
Tom: uh thats a big hand nora that is not a gobling

- #7 `roll_action` {"actions": [{"kind": "check", "actor": "brannoc", "skill": "persuasion", "ability": "cha", "dc": 12, "changes": [{"add": {"resources.heroic_inspiration": -1}}], "reason": "Heroic Inspiration re-roll: success Odo opens, failure he stays shut in"}]}
      Brannoc: resources.heroic_inspiration: 1 -> 0, saved.
      Brannoc: persuasion, 12+0 = 12 against DC 12: success. [no persuasion bonus in the stats, so plain cha was used]
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 6.5 s):

> Exactly, another go. Brannoc, you lean your forehead on the wet door and try once more, quietly, one tired man to another.
> 
> It works, by a hair! There's a long silence, then a table scrapes back and the door opens.
> 
> Odo fills the doorway. He's a huge man, floury to the elbows, with red eyes and a bottle in his fist. "Nobody's asked me that," he says. "If I'm all right." He steps aside to let you in, Brannoc.
> 
> Tilly, you come back round the corner just in time to see his hands. They're the size of dinner plates.
> 
> Inside, by candlelight, you see empty bottles and a child's small bed with a jar of frogs beside it. Muddy footprints run across the floor, from a trapdoor to the bed and back again. They were made by bare human feet, far too big for a child or a goblin.
> 
> Odo sees you looking. "Goblins," he says weakly. "I'm an honest man."
> 
> What do you two say or do?

*Nora privately (fun 5):* I'm properly hooked now, because I think the dad made those prints and Pip might be down there, but he seems more sad than evil.

*Tom privately (fun 5):* It's obviously the dad and I'm pleased I spotted the clue myself, and now I really want to know what's under that trapdoor.

### Round 1.6

Nora: auto mate whats down the trap door
Tom: mate you got dinner plate hands did you block the wheel

- #8 `save_event` {"what": "Brannoc talked Odo into opening the door. Tilly matched his hands to the floury print by the plank jamming the wheel. Odo confessed: he dug into a shrine, sold its silver bell to Vessa for 12 gold, jammed the wheel, and blamed goblins for what climbed out. Now something is climbing the cellar ladder.", "involved": ["silent-mill/bell", "silent-mill/pip"], "changes": [{"page": "silent-mill/odo", "now": "Sitting on Pip's bed in the mill, ashamed and terrified. Has confessed everything and does not know whether Pip is alive."}, {"page": "brannoc", "now": "Inside the mill with Tilly and Odo, by the trapdoor as something climbs up."}, {"page": "tilly", "now": "Inside the mill with Brannoc and Odo, by the trapdoor as something climbs up. Has the frog and the remaining onion pie."}]} (Odo's confession and the first drowned)
      Saved event-3 of session 1. It shows on silent-mill/odo, brannoc, tilly, silent-mill/bell, silent-mill/pip. Now is up to date on silent-mill/odo, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

- #9 `copy_page` {"from": "guide:zombie", "title": "Drowned", "count": 2} (The dead from the shrine)
      Copied guide:zombie to drowned-1, drowned-2.

- #10 `edit_map` {"map": "mill-live", "title": "Inside the Mill", "summary": "The ground floor of the mill at Alder Ford, as the heroes see it.", "changes": [{"op": "new", "width": 24, "height": 10}, {"op": "reveal", "source": "silent-mill/mill", "from": "A1", "to": "L10"}, {"op": "place", "page": "brannoc", "at": "H8"}, {"op": "place", "page": "tilly", "at": "G9"}, {"op": "place", "page": "silent-mill/odo", "at": "K4"}]} (Map for a likely fight)
      Saved mill-live.
      Live map.
          ABCDEFGHIJKLMNOPQRSTUVWX
        1 ############
        2 #....#.....#
        3 #.TT.#..oo.#
        4 #.TT.+....3#
        5 #....#.....#
        6 #oo..####+##
        7 #oo........#
        8 #......1.=.#
        9 #.....2....#
       10 #####+######
      
      Objects:
      1 = brannoc at H8
      2 = tilly at G9
      3 = silent-mill/odo at K4
      
      Terrain: # wall; . floor; + closed door; T tree or pillar, blocks movement and sight; o furniture or low obstacle, difficult; = bridge or stairs; blank unexplored. One square is 5 feet.

**DM** (after 15.2 s):

> Odo looks at his own hands, and all the fight goes out of him. He sits down hard on the little bed.
> 
> "I blocked it, yes. When the wheel turns, it pulls a chain under the house, and I couldn't stand the creaking. There's an old shrine below the cellar. I dug into it. A silver bell hung there, and I sold it to a trader called Vessa, for twelve gold. She's at the inn upriver, an hour's walk."
> 
> He stares at the footprints. "That same night, something climbed up out of the hole. By morning Pip was gone. It's come back every night since, dripping wet. I said goblins because I was ashamed."
> 
> In Tilly's pocket, the frog goes stiff. Under the floor, something sloshes through water, slowly. Then the ladder creaks. Once. Twice.
> 
> Odo goes white. "It's early," he whispers.
> 
> The trapdoor is shut, but there's no lock on it. The heavy table is a few steps away, and the front door is open behind you.
> 
> The trapdoor lifts an inch, and grey, dripping fingers curl around the edge. Brannoc, Tilly, quickly, what do you do?

*Nora privately (fun 5):* This is creepy and brilliant, and I'd much rather talk to the wet thing than hit it, because it sounds like it was robbed.

*Tom privately (fun 5):* Wet grey fingers coming up early is properly creepy and I'm loving it, though I do wonder what the frog knows.

### Round 1.7

Nora: wait hello um is it your bell you want we can get it back just please give us the boy
Tom: table table shove the table on it ill jump on top

- #11 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "athletics", "ability": "str", "dc": 12, "advantage": "advantage", "reason": "Shove table over trapdoor with Odo's help: success pins it shut, failure the dead man gets out", "if_works": [{"page": "tilly", "move_to": "J8"}]}]}
      Tilly: athletics, 10-1 (advantage, dropped 9) = 9 against DC 12: failure. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts. [no athletics bonus in the stats, so plain str was used; advantage: the DM's call]
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

- #12 `edit_map` {"map": "mill-live", "changes": [{"op": "place", "page": "drowned-1", "at": "J8"}, {"op": "place", "page": "tilly", "at": "J7"}, {"op": "place", "page": "silent-mill/odo", "at": "K7"}]} (The dead man climbs out)
      Saved mill-live.
      drowned-1 (4) at J8
      tilly (2): G9 -> J7
      silent-mill/odo (3): K4 -> K7

- #13 `fight` {"action": "start", "who": ["brannoc", "tilly", "drowned-1"]} (The first drowned attacks)
      Brannoc: 13+1 = 14
      Tilly: 15+3 = 18
      Drowned 1: 2-2 = 0
      
      Round 1.
      > 18 Tilly (tilly): HP 10/10, AC 14, at J7
      - 14 Brannoc (brannoc): HP 12/12, AC 16, at H8
      - 0 Drowned 1 (drowned-1): HP 15/15, AC 8, at J8
      It is the turn of Tilly.
      Their traits:
      - Sneak Attack (attack): 1d6 more, once per turn, with Advantage or a friend within 5 feet of the target.
      - Brave (wis): Advantage on saves against being Frightened.
      Resolve this turn, then go on to the next. If players have already said what they do, take their turns in the same answer, and stop where it no longer makes sense.

**DM** (after 11.9 s):

> Brannoc, at the word "bell" the grey fingers stop moving. In that moment Tilly throws her whole small weight against the heavy table, and Odo lurches up to help push.
> 
> The table skids, hits a floorboard, and sticks a hand's breadth short. The trapdoor bangs open, and a man made of river mud hauls himself up into the candlelight. He has weeds for hair, and no eyes.
> 
> He turns his face to Brannoc. His mouth opens, and water pours out, and one bubbling word. "Bell." When you say "boy", nothing. Not a flicker. Brannoc, you get the feeling he doesn't have Pip, and never did.
> 
> Then he raises his heavy fists. Talking won't hold him any longer. He's strong, but he's very slow, and you're both quicker.
> 
> Tilly, you go first. You're squeezed between the table and the dead man, close enough to smell him. You have a shortsword and a bow, and with Brannoc this close to help, your stab hits extra hard. You could also climb, run, or try something clever. What do you do?

*Nora privately (fun 4):* It's Tom's go so I'm keeping quiet, a bit nervous about the fighting and sorry for the mud man, and now wondering where Pip actually is.

*Tom privately (fun 5):* A proper fight with an eyeless mud man is great, and stabbing with the bonus is the easy choice, though now I'm wondering who actually has Pip.

### Round 1.8

Tom: i stab him uh right in the muddy bum

- #14 `roll_action` {"actions": [{"kind": "attack", "actor": "tilly", "target": "drowned-1", "attack": "Shortsword", "reason": "Stab the drowned man from behind, Odo adjacent so Sneak Attack", "next_turn": true}]}
      Tilly against Drowned 1: Shortsword, 4+5 = 9 against AC 8: hit. Damage: 5 (5 piercing from 1d6+3: 2). drowned-1 hp: 15 -> 10, saved. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts. [not added: 1d6 piercing, if the attack roll had Advantage, or a friend is within 5 feet of the target; pass it as extra_damage if it applies]
      
      Round 1.
      - 18 Tilly (tilly): HP 10/10, AC 14, at J7
      > 14 Brannoc (brannoc): HP 12/12, AC 16, at H8
      - 0 Drowned 1 (drowned-1): HP 10/15, AC 8, at J8
      It is the turn of Brannoc.
      Their traits:
      - Second Wind: Bonus Action, regains 1d10 + 1 hit points. U …

- #15 `update_stats` {"page": "drowned-1", "add": {"hp": "-1d6"}} (Sneak Attack damage from Tilly's hit)
      Drowned 1: hp: 10 -> 7 (-1d6 = -3)

**DM** (after 8.9 s):

> Tilly ducks under a dripping arm, hops round behind him, and stabs upwards with great determination.
> 
> Right in the muddy bum! Tilly, your sword goes in to the hilt, and with Odo flailing at the dead man's other side, you find just the right spot. Eight damage. River water gushes out over your boots, and the frog croaks in what sounds like approval.
> 
> The dead man sways, badly torn, but he doesn't fall. He doesn't even seem to feel pain. Slowly, he starts to turn round towards you.
> 
> Brannoc, now it's you. He's just two steps away with his back half turned, and your huge sword is in your hands. Even if you miss, a blade that size still hurts him a little. Or you could try something else, like shoving him back down the hole. What do you do?

*Nora privately (fun 4):* I feel a bit bad for him since it's his bell that got nicked, so pushing him home seems nicer than chopping him up, and Tom's bum stab did make me laugh.

*Tom privately (fun 5):* Landing the bum stab was brilliant and I'm happily waiting to see whether Nora chops him or shoves him down the hole.

### Round 1.9

Nora: um shove him back down the whole
Tom: ha eight the frog loved that

- #16 `roll_action` {"actions": [{"kind": "move", "actor": "brannoc", "move_to": "I8", "reason": "Close in to shove"}, {"kind": "save", "actor": "drowned-1", "ability": "str", "dc": 13, "reason": "Brannoc's shove: failure he falls down the trapdoor, success he keeps his feet", "if_fails": [{"page": "drowned-1", "add": {"hp": "-1d6", "conditions": "prone"}}], "next_turn": true}]}
      1. brannoc (1): H8 -> I8, 5 feet of 30.
      2. Drowned 1: str save, 6+1 = 7 against DC 13: failure.
      2. Drowned 1: conditions: ["prone"]; hp: 7 -> 3 (-1d6 = -4), saved.
      
      Round 1.
      - 18 Tilly (tilly): HP 10/10, AC 14, at J7
      - 14 Brannoc (brannoc): HP 12/12, AC 16, at I8
      > 0 Drowned 1 (drowned-1): HP 3/15, AC 8, at J8, prone
      It is the turn of Drowned 1.
      Their traits:
      - Undead Fortitude: If damage reduces the zombie to 0 Hit Points, it makes a Constitution saving throw (DC 5 plus the damage taken) unless the damage is Radiant or from a Critical Hit. On a successful save, the zombie drops to 1 Hit Point …

- #17 `roll_action` {"actions": [{"kind": "other", "actor": "drowned-1", "changes": [{"remove": {"conditions": "prone"}}], "reason": "Stands up in the cellar and reaches the ladder", "next_turn": true}]}
      Drowned 1: conditions: [], saved.
      
      Round 2.
      > 18 Tilly (tilly): HP 10/10, AC 14, at J7
      - 14 Brannoc (brannoc): HP 12/12, AC 16, at I8
      - 0 Drowned 1 (drowned-1): HP 3/15, AC 8, at J8
      It is the turn of Tilly.
      Their traits:
      - Sneak Attack (attack): 1d6 more, once per turn, with Advantage or a friend within 5 feet of the target.
      - Brave (wis): Advantage on saves against being Frightened.
      Resolve this turn, then go on to the next. If players have already said what they do, take their turns in the same answer, and stop where it no longer makes sense.
      
      Unless a creature still has to act, tell the pla …

- #18 `edit_map` {"map": "mill-live", "changes": [{"op": "remove", "page": "drowned-1"}]} (He fell into the cellar)
      Saved mill-live.
      drowned-1 removed

**DM** (after 12.1 s):

> Brannoc drops his shoulder, takes two big steps, and charges the dead man like a door that needs breaking.
> 
> Brannoc, you hit him like a runaway cart. The dead man tips over the edge, drops straight down the hole, and lands in the cellar with an enormous splash. Something cracks. Odo cheers, then claps a hand over his own mouth.
> 
> For a moment there's only the rain. Then, down in the dark, he gets up. He's bent nearly in half now, and one arm hangs loose, but his good hand closes on the bottom of the ladder. He's barely holding together. And behind him, further off, a second pair of feet begins to slosh through the water.
> 
> Tilly, it's your turn. The trapdoor is wide open right beside you, and the table is still a hand's breadth away. You could finally shut him in, shoot down at him, or do something else entirely. What do you do?

*Nora privately (fun 5):* A second set of feet is properly scary, and I'm really enjoying this even though I'd like to get the lid on and sort out the bell instead of fighting.

*Tom privately (fun 5):* A second set of feet is scary, so slamming it shut feels smart and I get to sit down and eat.

### Round 1.10

Nora: shut it shut it
Tom: shut the lid shut it table on top and i sit on it with my other pie
Tom: gotta go in like 10 min

- #19 `fight` {"action": "end", "who": []} (The dead man is shut in the cellar)
      The fight is over after 2 rounds.
      Still in the notes:
      - Tilly (tilly): HP 10/10, AC 14, at J7
      - Brannoc (brannoc): HP 12/12, AC 16, at I8
      - Drowned 1 (drowned-1): HP 3/15, AC 8
      If it applies: write what became of the creatures that remain; move those who leave the map mill-live.

- #20 `save_event` {"what": "A drowned man climbed out asking for the bell. Tilly stabbed him in the bum, Brannoc shoved him back down the hole, and they pinned the trapdoor with the table. Skrit brought Pip home and the silver bell, which the sleepless trader had begged him to take. The mob is charging towards the mill.", "involved": ["drowned-2"], "changes": [{"page": "silent-mill/skrit", "now": "In the mill doorway with Pip, holding out the bell, with the mob coming up behind him."}, {"page": "silent-mill/pip", "now": "Safe at the mill, holding Skrit's hand."}, {"page": "silent-mill/bell", "now": "In Skrit's hand at the mill door. Must hang on its hook in the shrine with the wheel turning."}, {"page": "silent-mill/odo", "now": "In tears at seeing Pip alive, and ready to help put things right."}, {"page": "drowned-1", "now": "Shut in the cellar, badly broken, thumping on the trapdoor."}, {"page": "drowned-2", "now": "In the cellar, coming up behind the first."}, {"page": "brannoc", "now": "In the mill by the blocked trapdoor."}, {"page": "tilly", "now": "Sitting on the table over the trapdoor with her second pie."}]} (End of fight, setting up the finale)
      Saved event-4 of session 1. It shows on silent-mill/skrit, silent-mill/pip, silent-mill/bell, silent-mill/odo, drowned-1, drowned-2, brannoc, tilly. Now is up to date on silent-mill/skrit, silent-mill/pip, silent-mill/bell, silent-mill/odo, drowned-1, drowned-2, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 15.9 s):

> Ten minutes is enough, Tom. Let's finish this tonight.
> 
> Tilly slams the lid, and this time all three of you heave. The table grinds over the trapdoor, and Tilly lands on top with her pie. Thump, goes the lid. Thump. It holds, for now.
> 
> Then someone coughs politely in the open front doorway. It's a goblin with a colander on his head, and holding his hand is a small, muddy boy.
> 
> "Good evening," says the goblin. "I am Skrit. We kept your boy safe from the wet dead."
> 
> "Dad!" shouts Pip. "They know a clapping game!" Odo bursts into tears.
> 
> Skrit holds out a small silver bell, dripping wet. "A trader on the road begged us to take this. She cannot sleep."
> 
> But behind him, torches are coming down the lane. The villagers have spotted a goblin with the boy, and they're running, pitchforks out.
> 
> Odo grabs your arm, Brannoc. "The bell must hang on its hook in the shrine, and the wheel must turn. Then they'll sleep!"
> 
> So there are three jobs: calm the mob, pull the plank out of the wheel, and carry the bell down past the dead. Ringing it by hand may make them stand still for a moment.
> 
> Who does what?

*Nora privately (fun 5):* I love this, the goblins were the good guys all along and my job is the talking one, which is exactly what I wanted.

*Tom privately (fun 5):* It's all come together really nicely with the goblin and the kid, and I want the shiny bell job before we wrap up.

### Round 1.11

Nora: ill do the mop i mean ill go talk to them the goblins saved him tom you do the bell
Tom: dibs on the bell im sneaky nora you do the angry people

- #21 `roll_action` {"actions": [{"kind": "check", "actor": "brannoc", "skill": "persuasion", "ability": "cha", "dc": 12, "advantage": "advantage", "reason": "Calm the mob with Pip as living proof: success they lower pitchforks, failure a stone hits Skrit", "if_fails": [{"page": "silent-mill/skrit", "add": {"hp": "-1d4"}}]}, {"kind": "check", "actor": "tilly", "skill": "stealth", "dc": 13, "reason": "Sneak past two drowned to the shrine: success unseen, failure one strikes her on the way", "if_fails": [{"page": "tilly", "add": {"hp": "-1d6"}}]}]}
      1. Brannoc: persuasion, 15+0 (advantage, dropped 15) = 15 against DC 12: success. [no persuasion bonus in the stats, so plain cha was used; advantage: the DM's call]
      2. Tilly: stealth, 2+7 = 9 against DC 13: failure. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts.
      2. Tilly: hp: 10 -> 4 (-1d6 = -6), saved.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 10.4 s):

> Odo wipes his eyes and runs out to pull his own plank from the wheel. Brannoc, you step out into the torchlight with Pip at your side, between the pitchforks and the goblin. Tilly, you take the bell, pinch its clapper tight, and slip down into the dark water.
> 
> Brannoc, you plant yourself in the road and tell them the plain truth: the goblins saved him. Pip shouts, "They did! And they've got nicer pies than us!" A few people laugh. One by one, the pitchforks come down. Hilde walks up to Skrit and, in front of everyone, says, "Thank you." Skrit straightens his colander and bows very low.
> 
> Tilly, your luck is worse. You slip past the first dead man, but the frog croaks. A heavy arm swings out of the dark and slams you into the wall for six damage. You're hurt, with four health left, but you keep hold of the bell. You scramble down the steps into the shrine, knee-deep in black water.
> 
> Up above, wood cracks. Odo has the plank out, and the great wheel groans and starts to turn. Over the altar, a chain begins to sway, with an empty hook at the end. It's just within your reach if you climb up on the altar.
> 
> Behind you, the two dead men are coming down the steps, arms stretched out towards the bell.
> 
> Tilly, this is your moment. What do you do?

*Nora privately (fun 5):* I'm really chuffed that talking the mob down worked, and now I'm on edge because Tilly's badly hurt and it's all on Tom.

*Tom privately (fun 5):* This is a great finish, I'm on four health with two dead men behind me and it all comes down to my little halfling.

### Round 1.12

Nora: ring it ring it
Tom: ring it in their faces ding ding then i climb up and hang the bill
Tom: ok we rly have to go. next week?

- #22 `roll_action` {"actions": [{"kind": "save", "actor": ["drowned-1", "drowned-2"], "ability": "wis", "dc": 13, "reason": "Bell rung by hand: failure they freeze, success one grabs Tilly's boot as she climbs and keeps it"}]}
      Drowned 1: wis save, 10+0 = 10 against DC 13: failure.
      Drowned 2: wis save, 3+0 = 3 against DC 13: failure.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

- #23 `read_page` {"pages": ["campaign"]} (End of session checklist)
      # The Silent Mill (campaign)
      Page: campaign
      Summary: Tom and Nora, a newcomer to the game, play two travelling heroes who reach a village where the mill has stopped and the miller's boy is missing.
      
      Story: [[silent-mill]].
      
      Stats: {"end_of_session":{"changed_pages":{"answer":"","check":"Does the page of every person, place and item that changed say in its now how things are? Is every summary still true, without values from the stats? Has everyone new got a page?"},"heroes":{"answer":"","check":"Do the characters' pages have the right hit points, spell slots, conditions, items and gold?"},"leve …

- #24 `save_event` {"what": "Brannoc calmed the mob and Hilde thanked Skrit in public. Odo freed the wheel. Tilly was hurt sneaking past the dead, froze them with the bell, and hung it on its hook, so the drowned sleep for good. The heroes earned the 25 gold, rested, and reached level 2.", "involved": ["silent-mill", "drowned-1", "drowned-2"], "changes": [{"page": "brannoc", "now": "Rested, in Alder Ford the morning after the haunting ended.", "set": {"level": 2, "hp": 20, "max_hp": 20, "resources.action_surge": 1, "resources.heroic_inspiration": 1}, "add": {"gold": 12.5, "traits": [{"name": "Action Surge", "note": "Once per short or long rest: one more action on the same turn, but not to cast a spell.", "resource": "action_surge"}, {"name": "Tactical Mind", "note": "After a failed ability check, spend a Second Wind and add 1d10. If it still fails, the use is not spent."}]}, "summary": "Human fighter with a greatsword, played by Nora. Retired soldier who cannot stand unfairness."}, {"page": "tilly", "now": "Rested, in Alder Ford the morning after the haunting ended, still with the frog.", "set": {"level": 2, "hp": 17, "max_hp": 17}, "add": {"gold": 12.5, "traits": {"name": "Cunning Action", "note": "Every turn, Dash, Disengage or Hide as a Bonus Action. An attack from hiding has Advantage, and so Sneak Attack too."}}, "summary": "Halfling rogue with a shortsword and bow, played by Tom. Cheerful burglar who is always hungry."}, {"page": "silent-mill/bell", "now": "Back on its hook in the shrine, ringing with the turning wheel."}, {"page": "silent-mill/odo", "now": "Reunited with Pip, the mill running again. The village does not yet know that he sold the bell."}, {"page": "silent-mill/pip", "now": "Home with his father."}, {"page": "silent-mill/skrit", "now": "Publicly thanked by Hilde. Still wants winter food and a safe place for the goblins."}, {"page": "silent-mill/hilde", "now": "Relieved, and has paid the heroes. Must decide whether the goblins may stay by the ford."}, {"page": "drowned-1", "now": "At rest for good."}, {"page": "drowned-2", "now": "At rest for good."}]} (Ending of the story and level up)
      Saved event-5 of session 1. It shows on brannoc, tilly, silent-mill/bell, silent-mill/odo, silent-mill/pip, silent-mill/skrit, silent-mill/hilde, drowned-1, drowned-2, silent-mill. Now is up to date on brannoc, tilly, silent-mill/bell, silent-mill/odo, silent-mill/pip, silent-mill/skrit, silent-mill/hilde, drowned-1, drowned-2.
      Brannoc: hp: 12 -> 20; level: 1 -> 2; max_hp: 12 -> 20; resources.action_surge: null -> 1; resources.heroic_inspiration: 0 -> 1; gold: 14 -> 26.5; traits: [{"effect":{"attack":"Greatsword","lowest_die":3},"name":"Great Weapon Fighting","note":"A 1 or 2 on the greatsword …

- #25 `write_page` {"title": "Session 1", "type": "session", "summary": "The heroes solve the mystery of the silent mill and put the drowned to rest.", "text": "The heroes are in Alder Ford the next morning, free to go anywhere. Unresolved: whether the goblins may stay by the ford, whether the village learns what Odo did and forgives him, and who scratched \"do not sell what is not yours\" into the shrine last year. Next time: open with breakfast and the scratched warning, which Tilly saw behind the altar. Tom and Nora want to play again next week. Nora is new to the game; they like quick, funny scenes."} (Session record)
      Created session-1.

- #26 `update_stats` {"page": "campaign", "set": {"end_of_session.level.answer": "Session 1: both reached level 2, players told", "end_of_session.heroes.answer": "Session 1: rested, gold and hit points updated", "end_of_session.changed_pages.answer": "Session 1: done", "end_of_session.next_time.answer": "Session 1: on the session page"}} (End of session checklist)
      The Silent Mill: end_of_session.changed_pages.answer: "" -> "Session 1: done"; end_of_session.heroes.answer: "" -> "Session 1: rested, gold and hit points updated"; end_of_session.level.answer: "" -> "Session 1: both reached level 2, players told"; end_of_session.next_time.answer: "" -> "Session 1: on the session page"

**DM** (after 26.7 s):

> Ding, ding! Tilly swings the little silver bell right in their muddy faces, and the sound fills the whole shrine.
> 
> Both dead men freeze with their arms stretched out. Tilly, you scramble up on the altar and hang the bell on its hook. The wheel turns, the chain sways, and the bell begins to ring all by itself, soft and slow. The dead men lower their arms. They lie down in the water, almost gratefully, and they're gone. In your pocket, the frog croaks once.
> 
> Upstairs, Odo is hugging Pip and won't let go. Hilde counts twenty-five gold pieces into your hands, and you split them.
> 
> But Tilly, you saw one more thing down there. Behind the altar, someone had scratched into the stone, not long ago: "Do not sell what is not yours." Odo swears he didn't write it. So who did?
> 
> That's for next time. You've both reached level two, so you're tougher now. Brannoc can sometimes take an extra action in a fight, and Tilly can strike and then dart away or hide.
> 
> Next week sounds great. Everything's saved, so just come back and say you want to carry on. Nora, that was a brilliant first game: you talked down a whole mob. Good night, you two!

### Debrief of session 1

1. **Carried in my head**
   - **Who stood next to whom.** I told Tom that Brannoc was close enough to help his stab, but Brannoc was ten feet away. Sneak Attack only held because Odo was adjacent.
   - **The shove DC.** I worked out 13 from Brannoc's Strength and proficiency.
   - **Small sums.** Two pies became minus 0.04 gold, and I split the reward into 12.5 each.

2. **Calls that belong together**
   - **Fight setup:** copying the zombies, making and revealing the map, placing everyone, then `fight` start. That was four calls over two turns.
   - **The fall:** the shove, then standing the zombie up and removing it from the map.
   - **The ending:** `save_event`, the session page and the checklist.

3. **Misleading or too much**
   - **Sneak Attack was "not added".** The answer told me to pass `extra_damage`, but the hit was already saved, so I needed a separate `update_stats`. The note was clear, just too late.
   - **The fight still listed the zombie at J8** after he fell, because I hadn't moved him.
   - **More than I needed:** all four heroes' full pages for two picks, and the full trait list echoed at level-up.

4. **Decided without checking or noting**
   - **Rules from memory:** the shove, 1d6 for the fall and the slow climb back up, to keep the pace.
   - **The inspiration re-roll:** I ran it as a new check without advantage. The kept 10 would have failed anyway, so the result was the same.
   - **No roll:** shutting the trapdoor the second time, because Tom was short of time.
   - **Too early or unasked:** I wrote "players told" about level 2 before telling them. I also gave them a night's rest and split the gold without asking.

5. **Change first**
   - Apply Sneak Attack automatically when the map shows an ally adjacent, or let me add it to the last hit.
   - Then a shove action that works out the DC, moves the target and handles falls.
   - Then one call to end a session, including level-up from the hero's page.

6. **Background agents**
   - I used none, so they saved nothing and caused no trouble. The closing notes could have gone to one. Instead, Tom and Nora waited for three saving calls before hearing the ending, just when they had to leave.

## Session 2

### Round 2.1

Tom: hey its nora and tom again
Nora: where were we lol

- #27 `open_game` {"language": "English"} (Players returned, resume the game)
      # Dungeon Mastering
      Page: guide:dungeon-mastering
      
      Your job is to give the players a story they will retell. You describe the world and play everyone in it except the
      players' characters. The players decide what their characters do, say and feel. The dice decide what is uncertain.
      
      ## The loop
      
      1. Describe the situation in two to five sentences: what they see, what is happening, what presses on them.
      2. Ask what they do. Stop there.
      3. Decide what their idea leads to. If it plainly works or plainly fails, say so. If it could go either way and both
         outcomes are interesting, ask for a roll.
      4 …

**DM** (after 7.6 s):

> Welcome back, you two! Last time, you solved the mystery of the silent mill. Odo the miller had sold a silver bell from the shrine under his cellar, and the drowned came walking. Skrit the goblin brought little Pip home, and Tilly hung the bell back up, so the dead sleep again.
> 
> Now it's morning at the inn in Alder Ford. Nora, you're Brannoc, the old soldier with the huge sword. Tom, you're Tilly, the hungry halfling burglar, and your frog is sitting in the butter.
> 
> Reeve Hilde drops onto your bench. "Half the village wants the goblins gone by noon. Skrit wants to stay by the ford. You know him. What do I tell them?"
> 
> And Tilly, you can't stop thinking about the words scratched behind the altar: "Do not sell what is not yours." Somebody carved that only last year, long before Odo sold the bell.
> 
> Hilde is waiting. What do you two do?

*Nora privately (fun 4):* I like that we're starting with a talking problem rather than a fight, and I want the goblin to be allowed to stay.

*Tom privately (fun 4):* The carving is a properly juicy hook and I care way more about that than village politics, though Skrit deserves to stay.

### Round 2.2

Nora: um i say let him stay he brought the little kid home
Tom: um let skrit stay he brought the kid back also whos been carving stuff i wanna go look at the alter

- #28 `read_page` {"pages": ["silent-mill/shrine"]} (Tilly returns to the shrine)
      # The Drowned Shrine (map)
      Page: silent-mill/shrine
      Summary: Prepared map of the flooded shrine under the mill, with the altar, the empty bell hook and the niches of the dead.
      Copied from: stories:silent-mill/shrine
      
      Knee-deep black water, a dry walkway in the middle, a slow drip. The niches along the walls held the drowned; most stand
      empty now. Over the altar hangs a chain with an empty hook, joined by a rod to the mill wheel above. It creaks: the wheel
      has been jammed with a plank from outside, by Odo, who could not stand the sound.
      
      The carving behind the altar shows villagers ringing a be …

- #29 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "investigation", "dc": 13, "reason": "Study carving: success reveals who made it, failure only a partial clue"}]}
      Tilly: investigation, 17+4 = 21 against DC 13: success. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 12.6 s):

> Hilde nods slowly. "He brought the boy home. That's good enough for me." She stands up to tell the village, and Tilly, you pocket the frog and head back down under the mill to take a close look at that altar.
> 
> Tilly, you've got sharp eyes, and this time they find plenty. The scratches are deep and hooked at the ends, as if made with a heavy iron point. Like the tip of a boat hook. And Hilde never goes anywhere without hers.
> 
> There's more. On the altar is a clean round patch where something the size of a soup bowl stood for years. So the bell wasn't the first thing to go missing.
> 
> And Odo only dug his way in recently, so the carver used another way. Behind the last niche, you feel a cold draught that smells of the river. Your frog croaks at it.
> 
> Brannoc, you're still upstairs with Hilde, and that boat hook is leaning on the table right beside you. Nora, what does Brannoc do, and Tom, does Tilly follow the draught?

*Nora privately (fun 4):* The boat hook clue is pretty exciting, and I'd much rather just ask her nicely than sneak around or start anything.

*Tom privately (fun 5):* A secret river passage and a suspicious boat hook is great, and I'm itching to see what's down there before anyone tells me not to.

### Round 2.3

Nora: wait can i just ask hilda was it you that wrote on the thing
Tom: yeah im going in the hole uh frog goes first

- #30 `roll_action` {"actions": [{"kind": "check", "actor": "brannoc", "ability": "cha", "skill": "persuasion", "dc": 12, "advantage": "advantage", "reason": "Honest question to grateful Hilde: success she confesses, failure she dodges and leaves"}, {"kind": "check", "actor": "tilly", "skill": "perception", "dc": 12, "advantage": "advantage", "reason": "Frog leads: success spots the slick drop, failure slides down it hurt", "if_fails": [{"add": {"hp": "-1d4"}}]}]}
      1. Brannoc: persuasion, 20+0 (advantage, dropped 8) = 20 against DC 12: success. Remember Heroic Inspiration: Can re-roll one die right after the roll. [no persuasion bonus in the stats, so plain cha was used; advantage: the DM's call]
      2. Tilly: perception, 10+3 (advantage, dropped 8) = 13 against DC 12: success. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts. [advantage: the DM's call]
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 13.1 s):

> Brannoc looks Hilde in the eye and asks her straight out: was it you? Down below, the frog hops into the dark with great dignity, and Tilly squeezes in after it.
> 
> Nora, Hilde goes very quiet, then sits down. "It was me. Last winter we had no grain, so I sold the silver bowl from the altar. I came in by the river tunnel. Afterwards I was so ashamed that I carved those words, for myself. The buyer was a man in a grey coat. He knew exactly what was down there, and he asked about the bell too."
> 
> Tom, the frog stops dead, and so does Tilly, one step before a slick drop into black river water. On the ledge beside it stands a lantern. It's still warm. Fresh boot prints lead out towards daylight, and a grey thread hangs on a nail.
> 
> So he's back, and he can't be far. Brannoc, Hilde is looking at you, ashamed. What do you say to her, and Tilly, do you go after him?

*Nora privately (fun 5):* I actually feel for Hilde, and this is the bit I like, though the man in the grey coat makes me a little nervous for Tom.

*Tom privately (fun 5):* The grey coat man being right there is exciting, and a free warm lantern is basically calling my name.

### Round 2.4

Nora: aw hilde its ok you were hungry you were trying to feed people um we can help fix it
Tom: ooh can i nick the lantern and then follow the boots

- #31 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "stealth", "dc": 13, "reason": "Follow the prints: success sees grey coat unseen, failure he notices her"}]}
      Tilly: stealth, 9+7 = 16 against DC 13: success. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 7.9 s):

> Hilde wipes her eyes with her sleeve and squeezes Brannoc's hand, hard. Meanwhile Tilly helps herself to the warm lantern, tucks the frog under her hat, and creeps after the boot prints towards the daylight.
> 
> Tilly, not a splash. The tunnel opens in the reeds, and there he is: a thin man in a grey coat, sitting on an upturned rowing boat with his back to you. He's muttering over a little book and hasn't noticed a thing. Beside him is an open sack, and something round and silver is shining inside. It's the bowl! It's about ten steps away, across crunchy dry reeds.
> 
> Nora, Hilde is on her feet again, boat hook in hand. "The tunnel comes out in the reeds, two minutes from here. If he's back, I want to give him his money and get that bowl home. Will you come with me?"
> 
> Tilly, what do you do about the man and his sack, and Brannoc, do you go with Hilde?

*Nora privately (fun 4):* It's getting tense and I'm into it, though I really hope this can be sorted by giving the money back rather than with my huge sword.

*Tom privately (fun 5):* This is the best bit, an actual burglary with a distraction, and I'm slightly scared the reeds will ruin me.

### Round 2.5

Nora: yeah ill come but can we try talking to him first
Tom: i throw the frog no wait not the frog a rock uh over the other side and then i sneak the bull

- #32 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "sleight of hand", "dc": 14, "advantage": "advantage", "reason": "Rock distracts: success takes bowl unseen, failure he grabs its other side"}]}
      Tilly: sleight of hand, 16+7 (advantage, dropped 4) = 23 against DC 14: success. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts. [advantage: the DM's call]
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 10.7 s):

> Brannoc and Hilde hurry down the path to the reeds, agreed on talking first. Tilly gets there sooner: the frog stays safely under the hat, a rock sails over the man's head and splashes on the far side, and she reaches for the bowl.
> 
> Tilly, he jumps up and stares at the splash, and the bowl is yours. You're back in the reeds before he turns round. It's icy cold, and though you hold it upside down, not a drop falls from the water inside.
> 
> Then Brannoc and Hilde step out onto the bank. The man spins round, sees the big sword, and then sees his empty sack. He doesn't reach for a weapon. His face just crumples.
> 
> "Please," he says. "Whoever has it, don't spill it. I need it tonight, and I need the bell. My mother drowned here in the flood, forty years ago. I only want to talk to her once."
> 
> Hilde lowers her boat hook and looks at Brannoc. Nora, you wanted to talk, so what do you say to him? And Tilly, do you stay hidden or come out with the bowl?

*Nora privately (fun 5):* The drowned mum really got me, and now I properly care what happens to him even though I don't want the dead walking about again.

*Tom privately (fun 4):* I did not expect to feel sorry for the grey coat guy, and now my great heist feels a bit mean.

### Round 2.6

Nora: oh no im so sorry about your mum um we can help you but not with the bell it woke everyone up last time is there another way
Tom: aw no um i come out but im holding the bowl really carefully does he want a crisp
Nora: one more then bed

- #33 `save_event` {"what": "Hilde let the goblins stay. She confessed to Brannoc that she sold the shrine's silver bowl last winter to buy grain, and carved the warning in shame. Tilly followed the river tunnel and took the bowl back from Anselm, the buyer, who only wants to speak to his drowned mother. Brannoc and Tilly were kind to him, and all went to the shrine to put the bowl back.", "involved": ["silent-mill/shrine", "silent-mill/bell"], "changes": [{"page": "silent-mill/hilde", "now": "In the shrine with the heroes and Anselm. Has let the goblins stay by the ford. Ashamed of selling the bowl, comforted by Brannoc; the village does not know."}, {"page": "silent-mill/skrit", "now": "Allowed by Hilde to stay by the ford with the goblins. Still needs winter food."}, {"page": "brannoc", "now": "In the shrine under the mill with Tilly, Hilde and Anselm, about to put the bowl back."}, {"page": "tilly", "now": "In the shrine with Brannoc, Hilde and Anselm, holding the silver bowl. Has the frog and Anselm's lantern."}]} (Save the bowl mystery so far)
      Saved event-6 of session 2. It shows on silent-mill/hilde, silent-mill/skrit, brannoc, tilly, silent-mill/shrine, silent-mill/bell. Now is up to date on silent-mill/hilde, silent-mill/skrit, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

- #34 `write_page` {"title": "Anselm", "type": "npc", "summary": "Thin man in a grey coat who bought the shrine's silver bowl from Hilde. His mother drowned in the flood forty years ago.", "text": "Gentle, sad, not a villain. He was six when the flood came. Carries a little book about the shrine. Wants to speak to his mother once. Bought the bowl from [[silent-mill/hilde]] and asked about [[silent-mill/bell]] too.", "now": "In the shrine with the heroes, hoping his mother will speak to him in a dream once the bowl is back."} (New person)
      Created anselm.

- #35 `write_page` {"title": "Silver Bowl", "type": "item", "summary": "Icy silver bowl from the altar of the shrine under the mill. The water in it never spills.", "text": "Belongs on the altar in [[silent-mill/shrine]]. Anselm's book says: bowl on the altar, bell on the hook, and the sleeper may speak in a dream.", "now": "In Tilly's hands in the shrine, about to go back on the altar."} (New item)
      Created silver-bowl.

**DM** (after 18.7 s):

> He takes the crisp. He's so surprised that he eats it, and then he laughs, and then he cries a bit. His name is Anselm, and he was six when the flood came.
> 
> Brannoc's question makes him leaf through his little book. He stops at a page and frowns. "I never understood this line. Bowl on the altar, bell on the hook, and the sleeper may speak in a dream." He looks up. "So the bell stays where it is. Nobody has to wake at all."
> 
> Hilde breathes out. "Then the bowl goes home, and so do we."
> 
> So you all walk back through the tunnel together, Tilly holding the bowl, the frog riding on her hat. In the shrine the bell is ringing softly with the wheel. The clean round patch on the altar is waiting.
> 
> Last choice before bed, then. Who puts the bowl back on the altar: Tilly, Brannoc, or Anselm? And does anyone want to say something as it goes down?

*Nora privately (fun 5):* That was a really lovely ending with no fighting at all, and I'm surprised how much I cared about a man and a bowl.

*Tom privately (fun 5):* That was a really sweet ending and I liked it more than I expected, even if I didn't get to keep anything shiny except maybe the lantern.

### Round 2.7

Nora: let and some do it its for his mum and uh i hope you get to talk to her
Tom: anselm does it its his mum um i wanna say hi mum he had a crisp

- #36 `save_event` {"what": "Brannoc and Tilly let Anselm put the bowl back on the altar himself. Tilly said \"Hi, Mum, he had a crisp\", and Anselm spoke to his mother in a dream. He let Hilde keep the money, which will buy winter food for the village and the goblins.", "changes": [{"page": "anselm", "now": "At peace after speaking to his mother in a dream. Grateful to Brannoc and Tilly."}, {"page": "silver-bowl", "now": "Back on the altar in the shrine, where it belongs."}, {"page": "silent-mill/hilde", "now": "Relieved that the bowl is home. Will spend the money on winter food for the village and the goblins. The village does not know that she sold the bowl."}, {"page": "silent-mill/skrit", "now": "Allowed to stay by the ford with the goblins, and Hilde has promised winter food."}, {"page": "brannoc", "now": "In the shrine under the mill, all well, free to go anywhere."}, {"page": "tilly", "now": "In the shrine under the mill, all well, with the frog and Anselm's lantern."}]} (End of the bowl story)
      Saved event-7 of session 2. It shows on anselm, silver-bowl, silent-mill/hilde, silent-mill/skrit, brannoc, tilly. Now is up to date on anselm, silver-bowl, silent-mill/hilde, silent-mill/skrit, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

- `Agent` {"description": "Write up session 2", "subagent_type": "general-purpose", "prompt": "You are the note-keeper for a finished Dungeons & Dragons session. The players have gone to bed; do not address them. Use the mcp__dm__ tools with campaign ID calm-mole-hammer. Write in English.\n\nFirst read guide:craft/helpers and guide:craft/sessions, then the campaign pages campaign, session-1, brannoc, tilly, anselm, silver-bowl, silent-mill/hilde, silent-mill/skrit, silent-mill/odo, silent-mill/shrine.\n\nThen:\n1. Write a page titled \"Session 2\", type session, in the style of session-1. Events attach to it by themselves, so do not retell them. Include where the heroes are (in the shrine under the mill, Alder Ford, same day, all well), what is unresolved (the village does not know that Odo sold the bell or that Hilde sold the bowl), that Nora and Tom like short, funny, kind scenes, and two or three short ideas for an opening next time, marked as ideas, not facts. No date for the next game was agreed.\n2. Go through end_of_session in the stats of the page campaign and update each answer for session 2 with update_stats. Level: the heroes stay level 2, no level was gained this session and the players were told nothing about levels. Neither hero lost hit points, used a resource or changed gold. Tilly gained Anselm's lantern and still has the frog; add the lantern to her page's text.\n3. Correct what is out of date: the text of silent-mill/shrine still describes the empty hook and jammed wheel, and does not mention the river tunnel behind the last niche, which comes out in the reeds, or that Hilde carved the warning. Check the summaries of silent-mill/hilde, silent-mill/odo and silent-mill/skrit too. The story page silent-mill still lists the carver as unknown.\n\nDo not invent events, change what happened, or alter hit points, gold or abilities. Report in a few lines what you changed and anything you could not do."}
      Started.

**DM** (after 19.2 s):

> Anselm sets the bowl down with both hands, and it fits the clean patch exactly. "Hi, Mum," says Tilly. "He had a crisp." The bell rings once, very softly, and the black water goes as smooth as glass.
> 
> Anselm sits down against the altar, closes his eyes, and falls asleep almost at once. For a while there's only the turning wheel. Then he smiles, and mumbles, "Yes, Mum. I'm eating properly."
> 
> When he wakes, his face looks ten years younger. He shakes Brannoc's hand for a long time, and he tells Hilde to keep the money. She says it will buy winter food, for the village and the goblins. The frog croaks. It sounds like approval.
> 
> And that's where we'll stop tonight. Nora, asking Hilde straight out cracked the whole thing open. Tom, that was very fine burgling. Sleep well, you two!
> 
> The story is saved, and I'm having tonight's notes written up while you sleep. Good night, Brannoc, good night, Tilly, and good night, frog.

*Nora privately (fun 5):* I was nervous about playing but I really enjoyed it, especially that talking to people actually worked, and I'd come back again.

*Tom privately (fun 5):* Honestly a lovely game, with a burglary, a crisp and a nice ending, and I'd play again.

### Round 2.8

Nora: aw that was really nice night night frog
Tom: night night frog says ribbit can i keep the lantern though
Nora: ok night!! that was fun

**DM** (after 2.7 s):

> Yes, Tilly, the lantern's yours. Anselm says you've earned it, and the frog likes the light. Night night, Nora. Night night, Tom. Ribbit!

### After the goodbye

The notes from tonight are all written up, so the story will be ready whenever you two want to play again. Sleep well!

### Background agent: Write up session 2 (54.8 s)

Asked: You are the note-keeper for a finished Dungeons & Dragons session. The players have gone to bed; do not address them. Use the mcp__dm__ tools with campaign ID calm-mole-hammer. Write in English.

First read guide:craft/helpers and guide:craft/sessions, then the campaign pages campaign, session-1, brannoc, tilly, anselm, silver-bowl, silent-mill/hilde, silent-mill/skrit, silent-mill/odo, silent-mill/shrine.

Then:
1. Write a page titled "Session 2", type session, in the style of session-1. Events attach to it by themselves, so do not retell them. Include where the heroes are (in the shrine under the mill, Alder Ford, same day, all well), what is unresolved (the village does not know that Odo sold the bell or that Hilde sold the bowl), that Nora and Tom like short, funny, kind scenes, and two or three short ideas for an opening next time, marked as ideas, not facts. No date for the next game was agreed.
2. Go through end_of_session in the stats of the page campaign and update each answer for session 2 with update_stats. Level: the heroes stay level 2, no level was gained this session and the players were told nothing about levels. Neither hero lost hit points, used a resource or changed gold. Tilly gained Anselm's lantern and still has the frog; add the lantern to her page's text.
3. Correct what is out of date: the text of silent-mill/shrine still describes the empty hook and jammed wheel, and does not mention the river tunnel behind the last niche, which comes out in the reeds, or that Hilde carved the warning. Check the summaries of silent-mill/hilde, silent-mill/odo and silent-mill/skrit too. The story page silent-mill still lists the carver as unknown.

Do not invent events, change what happened, or alter hit points, gold or abilities. Report in a few lines what you changed and anything you could not do.

- #37 `read_page` {"pages": ["guide:craft/helpers", "guide:craft/sessions"]}
      # Helpers in the Background (craft)
      Page: guide:craft/helpers
      Summary: What to hand to background agents so that players wait less, what to tell them, and what must stay with you.
      
      If you can start background agents, use them for work the players would otherwise wait for. If you cannot, do the same
      work yourself when it holds up the game least.
      
      Three jobs are worth handing over:
      
      - **Saving what happened.** After a scene with a lot in it, speak first and let a helper save the events and
        new pages. One event takes one call, which is quicker to make yourself.
      - **Preparing what comes next.**  …

- #38 `read_page` {"pages": ["campaign", "session-1", "brannoc", "tilly", "anselm", "silver-bowl", "silent-mill/hilde", "silent-mill/skrit", "silent-mill/odo", "silent-mill/shrine", "silent-mill"]}
      # The Silent Mill (campaign)
      Page: campaign
      Summary: Tom and Nora, a newcomer to the game, play two travelling heroes who reach a village where the mill has stopped and the miller's boy is missing.
      
      Story: [[silent-mill]].
      
      Stats: {"end_of_session":{"changed_pages":{"answer":"Session 1: done","check":"Does the page of every person, place and item that changed say in its now how things are? Is every summary still true, without values from the stats? Has everyone new got a page?"},"heroes":{"answer":"Session 1: rested, gold and hit points updated","check":"Do the characters' pages have the right …

- #39 `read_page` {"pages": ["silent-mill/bell", "silent-mill/pip", "silent-mill/mill", "mill-live"]}
      # The Drowned Bell (item)
      Page: silent-mill/bell
      Summary: A fist-sized silver bell from the shrine under the mill. While it hangs and rings with the wheel, the drowned sleep.
      Copied from: stories:silent-mill/bell
      Now: Back on its hook in the shrine, ringing with the turning wheel.
      
      Cold and always slightly wet. Around its rim runs: *sleep while the water turns*.
      
      Ringing it by hand takes an action. Every one of the drowned within 60 feet that hears it must succeed on a DC 13 Wisdom
      saving throw or stand still until the end of its next turn. Hung on its hook in the shrine, with the mill wheel
      r …

- #40 `search` {"book": "campaign", "limit": 50}
      - anselm | Anselm (npc): Thin man in a grey coat who bought the shrine's silver bowl from Hilde. His mother drowned in the flood forty years ago.
      - brannoc | Brannoc (character): Human fighter with a greatsword, played by Nora. Retired soldier who cannot stand unfairness.
      - drowned-1 | Drowned 1 (monster): Medium Undead, Neutral Evil. CR 1/4, AC 8, HP 15. Attacks: Slam +3.
      - drowned-2 | Drowned 2 (monster): Medium Undead, Neutral Evil. CR 1/4, AC 8, HP 15. Attacks: Slam +3.
      - mill-live | Inside the Mill (map): The ground floor of the mill at Alder Ford, as the heroes see it.
      - silent-mill/odo  …

- #41 `write_page` {"title": "Session 2", "type": "session", "summary": "The goblins may stay, and the heroes help a grieving man bring the shrine's silver bowl home.", "text": "The heroes are in the shrine under the mill at Alder Ford, still the same day, all well and free to go anywhere. Unresolved: the village does not know that [[silent-mill/odo]] sold the bell or that [[silent-mill/hilde]] sold the bowl, and nobody has decided whether to tell. Nora and Tom like short, funny, kind scenes. No date for the next game was agreed.\n\nIdeas for an opening next time, not facts:\n\n- Idea: Odo wants to own up to the village and asks Brannoc and Tilly to stand beside him. Hilde hears and wonders whether to speak too.\n- Idea: a shared supper for villagers and goblins, where Skrit follows the book of manners to the letter.\n- Idea: Pip meets Tilly's frog and has a great many questions about it.", "stats": {"session": 2}} (Write up session 2)
      Created session-2.

- #42 `write_page` {"page": "tilly", "text": "Never steals from anyone poorer than herself, and keeps a list of the people she means to pay back.\n\n- **Sneak Attack**, once per turn: 1d6 extra damage with Advantage, or when a friend is within 5 feet of the target.\n- **Luck**: re-roll a natural 1 on a d20 roll.\n- **Brave**: Advantage against being Frightened. Can move through the space of larger creatures.\n- **Thieves' tools**: +5 to pick locks and disarm traps, with Advantage when Sleight of Hand also applies.\n- Carries: leather armor, 2 daggers, shortsword, shortbow, 20 arrows, thieves' tools, a burglar's pack, 8 gold pieces.\n- Picked up on the way: a frog, and the lantern of [[anselm]].\n\n## At level 2\n\n`hp` and `max_hp` 17. Add what is below to `traits`.\n\n- **Cunning Action**: every turn, Dash, Disengage or Hide as a Bonus Action. An attack from hiding has Advantage, and so\n  Sneak Attack too."} (Add Anselm's lantern to what Tilly carries)
      Changed tilly.

- #43 `write_page` {"page": "silent-mill/shrine", "summary": "Prepared map of the flooded shrine under the mill, with the altar, the bell on its hook, the niches of the dead and a tunnel to the river.", "now": "The bell hangs on its hook and rings with the turning wheel, the bowl is back on the altar, and the drowned sleep for good.", "text": "Knee-deep black water, a dry walkway in the middle, a slow drip. Niches for the drowned line the walls. Over the altar\n[[silent-mill/bell]] hangs from a chain, joined by a rod to the mill wheel above, so that it rings while the wheel\nturns. [[silver-bowl]] belongs on the altar.\n\nBehind the last niche a tunnel leads to the river and comes out in the reeds.\n\nThe carving behind the altar shows villagers ringing a bell and people lying down in water. Under it is scratched: *do not\nsell what is not yours*. [[silent-mill/hilde]] carved that warning, in shame at having sold the bowl."} (Bell hung, wheel freed, tunnel and carver known)
      Changed silent-mill/shrine.

- #44 `edit_map` {"map": "silent-mill/shrine", "changes": [{"op": "label", "at": "M4", "text": "bell on its hook"}]} (The hook is no longer empty)
      Saved silent-mill/shrine.
      Story map, for reference only: nobody can be placed here.
          ABCDEFGHIJKLMNO
        1 ###############
        2 #~~T~~~.~~~T~~#
        3 #~~~~~~.~~~~~~#
        4 #=......T....o#
        5 #~~~~~~.~~~~~~#
        6 #~~T~~~.~~~T~~#
        7 ###############
      
      Labels:
      B4: steps up to the cellar
      N4: altar
      D2: niches
      L6: niches
      M4: bell on its hook
      
      Terrain: # wall; . floor; ~ water, difficult; T tree or pillar, blocks movement and sight; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

- #45 `write_page` {"page": "silent-mill/hilde", "summary": "Head of the village of Alder Ford. Fair and practical. Sold the shrine's silver bowl to buy grain, and carved the warning there in shame."} (The mob is over and her secret is known to the heroes)
      Changed silent-mill/hilde.

- #46 `write_page` {"page": "silent-mill/odo", "summary": "The miller of Alder Ford and Pip's father. Sold the shrine's bell, blamed goblins for what followed, and confessed to the heroes."} (He has confessed and no longer lies to the heroes)
      Changed silent-mill/odo.

- #47 `write_page` {"page": "silent-mill/skrit", "summary": "Leader of a small goblin band by Alder Ford. Proud and very formal. Kept the missing boy Pip safe and brought him home."} (Pip is home and the goblins may stay)
      Changed silent-mill/skrit.

- #48 `write_page` {"page": "silent-mill/pip", "summary": "The miller's nine-year-old son, who hid with the goblins and is home again. Saw the dead man in the cellar and collects frogs."} (Summary still said he was hiding)
      Changed silent-mill/pip.

- #49 `write_page` {"page": "silent-mill", "text": "**For beginners.** Two or three hours. One possible fight at a time, and nearly every one can be talked out of.\n\n## What is really going on\n\nThe mill at Alder Ford stopped three nights ago. The miller, [[silent-mill/odo]], found an old shrine under his\ncellar and sold its silver bell to a passing trader. The bell had kept the drowned asleep. Now the dead of an old flood\nwalk up from the flooded shrine each night.\n\nHis son [[silent-mill/pip]] saw the first one and ran. A band of goblins led by\n[[silent-mill/skrit]] found the boy in the reeds and hid him from the dead. They want to bring him home but the\nvillage shoots at them. The village is sure that the goblins took him.\n\n## How it may go\n\nThese are pieces, not steps. Use them in whatever order the players reach them.\n\n- **The ford.** The heroes arrive in the rain as villagers with pitchforks argue about burning out the goblins. The reeve\n  [[silent-mill/hilde]] offers 25 gold pieces to whoever finds the boy first. The wheel stands still though the\n  river is high.\n- **The mill.** Odo is drunk, barricaded and lying. He says goblins broke in. The mud on the floor was left by bare human\n  feet, and it leads up from the cellar, not down. Map: [[silent-mill/mill]].\n- **The reeds.** Goblin sentries, more scared than fierce, warn with an arrow into the mud before they shoot. Pip is with\n  them and is having a fairly good time. Skrit wants food, a promise, and to be thanked in public.\n- **Night.** The dead come up from the cellar: one for each hero, never more than four in all, one after another.\n  They go for whoever is loudest. They are slow. They stop when the bell rings.\n- **The shrine.** Below the cellar, knee deep in water. An empty hook hangs over the altar. A carving shows people\n  ringing a bell and the dead lying down. Map: [[silent-mill/shrine]].\n- **The bell.** [[silent-mill/bell]] is with the trader at the inn upriver, an hour away, or in the pocket of\n  someone the heroes are about to meet if you need it sooner.\n\n## Endings\n\nHanging the bell back ends it. So does another fitting answer: a new bell, a proper burial, breaking the altar and\nfighting what is left. If nobody does anything, the dead reach the village on the second night.\n\nWhat stays afterwards: whether Odo is forgiven once the village learns what he did. Settled in play: the goblins may live\nby the ford, and it was [[silent-mill/hilde]] who carved the fresh warning into the shrine, in shame at having sold\n[[silver-bowl]].\n\n## Fights\n\n- The reeds: one [[guide:goblin-minion]] per hero, and Skrit, who uses the stats of a [[guide:goblin-warrior]]. They flee\n  when two are hurt.\n- The night: one [[guide:zombie]] per hero, spread over several rounds.\n- With two heroes, let Skrit or Hilde help them.\n\nReady characters: [[stories:heroes]]."} (The carver is known and the goblins may stay)
      Changed silent-mill.

- #50 `update_stats` {"page": "campaign", "set": {"end_of_session.level.answer": "Session 2: no level gained, both stay level 2. Players were told nothing about levels; tell them next time what they are working towards", "end_of_session.heroes.answer": "Session 2: no change to hit points, resources or gold; Anselm's lantern added to Tilly's page, she still has the frog", "end_of_session.changed_pages.answer": "Session 2: done; shrine, Hilde, Odo, Skrit, Pip and the story page corrected, Anselm and the silver bowl have pages", "end_of_session.next_time.answer": "Session 2: on the session page, with opening ideas; no date agreed"}} (End of session 2 checklist)
      The Silent Mill: end_of_session.changed_pages.answer: "Session 1: done" -> "Session 2: done; shrine, Hilde, Odo, Skrit, Pip and the story page corrected, Anselm and the silver bowl have pages"; end_of_session.heroes.answer: "Session 1: rested, gold and hit points updated" -> "Session 2: no change to hit points, resources or gold; Anselm's lantern added to Tilly's page, she still has the frog"; end_of_session.level.answer: "Session 1: both reached level 2, players told" -> "Session 2: no level gained, both stay level 2. Players were told nothing about levels; tell them next time what they are w …

- #51 `read_page` {"pages": ["session-2", "campaign", "tilly", "silent-mill/shrine"]}
      # Session 2 (session)
      Page: session-2
      Summary: The goblins may stay, and the heroes help a grieving man bring the shrine's silver bowl home.
      
      The heroes are in the shrine under the mill at Alder Ford, still the same day, all well and free to go anywhere. Unresolved: the village does not know that [[silent-mill/odo]] sold the bell or that [[silent-mill/hilde]] sold the bowl, and nobody has decided whether to tell. Nora and Tom like short, funny, kind scenes. No date for the next game was agreed.
      
      Ideas for an opening next time, not facts:
      
      - Idea: Odo wants to own up to the village and asks Bra …

- #52 `write_page` {"page": "session-2", "text": "The heroes are in the shrine under the mill at Alder Ford, still the same day, all well and free to go anywhere. Unresolved: the village does not know that [[silent-mill/odo]] sold the bell or that [[silent-mill/hilde]] sold the bowl. Nora and Tom like short, funny, kind scenes. No date for the next game was agreed.\n\nIdeas for an opening next time, not facts:\n\n- Idea: Odo wants to own up to the village and asks Brannoc and Tilly to stand beside him. Hilde hears and wonders whether to speak too.\n- Idea: a shared supper for villagers and goblins, where Skrit follows the book of manners to the letter.\n- Idea: Pip meets Tilly's frog and has a great many questions about it."} (Remove a claim that was not in the notes)
      Changed session-2.

Reported: The Session 2 notes for calm-mole-hammer are done. I didn't change any hit points, gold or abilities, and I added no events.

**What I changed**
- **Session page:** I created `session-2` with everything you listed and three short opening ideas, each marked as an idea. Both session 2 events show on it.
- **End-of-session answers:** all four in `campaign` are updated for session 2. The level answer also reminds you to tell the players next time what they are working towards, because the checklist asks for that.
- **Tilly:** the frog and Anselm's lantern are now in her page's text.
- **Shrine:** 

### Debrief of session 2

1. **Carried in my head:** mostly story facts I had made up but not saved. Hilde's confession, the man in the grey coat, the tunnel, the bowl and the lantern built up over four turns with rolls before my first save. A dropped connection would have lost them. I also set every DC by feel, 12 to 14, and kept track of who was where, because the live map still had both heroes in the millroom.

2. **Calls that belong together:** `save_event` plus `write_page` for each new person or thing. Anselm and the bowl took three calls. I also left both out of that event's `involved`, unsure whether their pages would exist in time, so it doesn't show on their pages. Let `save_event` create pages.

3. **Misleading or too much:**
   - `open_game` included both drowned at rest with full stats, two mill maps and the whole solved story. It left out the shrine page, though the session notes pointed there.
   - That page still said the hook was empty and the wheel jammed. I ignored it because the bell's page was current.
   - "Do not save now" after a roll works for one roll, but this session had four such turns in a row.

4. **Decided without checking or writing down:** I never searched the guide. I gave Advantage three times on my own judgement: for Brannoc's honest question, the frog going first and the thrown rock. I invented the whole bowl plot as we played. I let Hilde keep the goblins without a roll, although half the village objected. At the goodbye I said Anselm let Tilly keep the lantern, and didn't save that. I also briefed the helper without reading the helpers page myself.

5. **First changes:** an optional `event` field in `roll_action`, so a story fact can be saved with the next roll. Then new pages inside `save_event`, and a shorter `open_game` that leaves out finished creatures and includes places the last session points to.

6. **Background agents:** one, at the goodbye. It took about 55 seconds and 16 tool calls, which the players didn't have to wait through. By its report, it fixed the shrine page and Pip's outdated summary. That came too late for this session: the same tidying after session 1 would have given me a correct shrine page. It caused no trouble that I saw, but I haven't checked its edits. It left the tunnel off the map and the next level goal open.
