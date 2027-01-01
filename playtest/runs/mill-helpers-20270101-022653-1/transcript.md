# Two beginners by voice, two short sessions, to see background agents at work: full record

## Session 1

### Round 1.1

Tom: hi can you run D and D for us, two of us, just give us characters and start
Nora: never played by the way

- `open_game` {"language": "English"} (New game for two players)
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

- #1 `start_campaign` {"title": "The Silent Mill", "summary": "Two new heroes, played by Tom and Nora, come to a village whose mill has stopped and whose miller's boy is missing.", "story": "stories:silent-mill"} (Quick start, beginner friendly)
      Started. The campaign's ID is ivory-trout-ladder. Pass it to every call from now on. The page "campaign" holds the checklist for ending a session. The story is now in the campaign notes, yours to change:
      
      ---
      
      # The Silent Mill (story)
      Page: silent-mill
      Summary: Easy, level 1, one evening, 2 to 4 players. A mill has stopped, the miller's boy is missing, and the village blames goblins. Mystery with a choice of whom to trust.
      Copied from: stories:silent-mill
      
      **For beginners.** Two or three hours. One possible fight at a time, and nearly every one can be talked out of.
      
      ## What is really going o …

- `read_page` {"pages": ["stories:heroes/*"]} (Pick two heroes)
      # Ready-Made Heroes (story)
      Page: stories:heroes
      Summary: Four level 1 characters for any story, one line each. Copy the chosen ones into the campaign.
      
      - **Brannoc**, a retired soldier with a huge sword who hates unfairness: [[stories:heroes/brannoc]]. The simplest to play.
      - **Tilly**, a cheerful burglar who is always hungry: [[stories:heroes/tilly]]. Sneaks, climbs, picks locks.
      - **Sister Ilse**, a stubborn healer who argues with her god: [[stories:heroes/ilse]]. Heals and hits.
      - **Fenn**, a curious young wizard who takes notes on everything: [[stories:heroes/fenn]]. Fragile and powerful. …

- #2 `copy_page` {"from": "stories:heroes/brannoc"} (Nora's hero)
      Copied stories:heroes/brannoc to brannoc.

- #3 `copy_page` {"from": "stories:heroes/tilly"} (Tom's hero)
      Copied stories:heroes/tilly to tilly.

- #4 `save_event` {"what": "Brannoc (played by Nora, a first-time player) and Tilly (played by Tom) reached Alder Ford in the rain. Hilde offered them 25 gold pieces to find Pip before the mob burns out the goblins.", "involved": ["silent-mill", "silent-mill/pip"], "changes": [{"page": "silent-mill/hilde", "now": "At the ford in the rain, holding back a dozen angry villagers with a boat hook. Has just offered the heroes the reward and waits for their answer."}]} (Opening scene)
      Saved event-1 of session 1. It shows on silent-mill/hilde, silent-mill, silent-mill/pip. Now is up to date on silent-mill/hilde.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 15.8 s):

> Welcome, both of you! Nora, you don't need to know any rules: I'll tell you what you see, you tell me what you'd do, and I'll handle the dice and numbers. Give me a moment to set the scene.
> 
> Hilde is waiting, and the crowd has gone quiet to hear your answer. You could ask her questions, head for the silent mill, go looking in the reeds, or try something else entirely. Nora, what does Brannoc do or say? And Tom, what's Tilly up to meanwhile?

*Nora privately (fun 3):* I skimmed the intro and I'm a bit nervous about being put on the spot with everyone waiting.

*Tom privately (fun 3):* I missed most of the setup and have no idea who Hilde is, but reeds sound like they might have a duck in them.

### Round 1.2

Nora: um whos hilde again
Tom: um is there like a duck in the reeds i wanna go look at the reeds

- #5 `save_event` {"what": "Tilly went to look at the reeds and found a duck on a nest that someone had sheltered with a woven roof. A warning arrow landed by her boot and a polite, scratchy voice asked her to come no closer.", "involved": ["brannoc", "silent-mill/hilde"], "changes": [{"page": "tilly", "now": "At the edge of the reeds, beside the duck's nest, with a warning arrow in the mud at her feet."}, {"page": "brannoc", "now": "Up at the ford next to Hilde, about thirty steps from Tilly. Saw the arrow land."}, {"page": "silent-mill/skrit", "now": "Hidden in the reeds near the duck's nest, has warned Tilly off with an arrow and a polite sentence. Will talk if weapons are put down."}]} (First contact in the reeds)
      Saved event-2 of session 1. It shows on tilly, brannoc, silent-mill/skrit, silent-mill/hilde. Now is up to date on tilly, brannoc, silent-mill/skrit.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 10.0 s):

> Hilde is the grey-haired woman with the boat hook, Nora. She runs the village, and she's the one offering you gold to find the missing boy, Pip.
> 
> Tilly, you slip past the crowd and down the bank to the edge of the reeds. They're twice your height. And yes, there is a duck, a fat brown one, glaring at you from a nest. Someone has put a little roof of woven reeds over it to keep the rain off.
> 
> You take one more step, and the duck ducks. An arrow smacks into the mud, an arm's length from your boot. From somewhere in the reeds, a scratchy voice calls out, very politely: "Good evening. Kindly come no closer."
> 
> Brannoc, you're still up by Hilde, about thirty steps away, but you saw that arrow land. The villagers haven't noticed yet.
> 
> Tilly, how do you answer the voice? And Brannoc, what do you do?

*Nora privately (fun 4):* The polite voice and the duck with a little roof are lovely, and the arrow actually made me worry for Tilly.

*Tom privately (fun 4):* A duck with its own roof and a polite guy shooting arrows is honestly great, I'm way more into this than the missing kid.

### Round 1.3

Nora: oh no um i go over there and say dont shoot we just wanna see the dock
Tom: uh hello is that your duck i like his little roof

- #6 `save_event` {"what": "Tilly praised the duck's roof and Brannoc asked the goblins not to shoot. Skrit came out, introduced himself and offered to talk about the boy if Brannoc puts the sword down. A villager with a torch has noticed them.", "involved": ["silent-mill/pip", "silent-mill/hilde"], "changes": [{"page": "silent-mill/skrit", "now": "Standing at the edge of the reeds with his bow lowered, charmed by the praise for his duck roof. Will talk about Pip once Brannoc's sword is on the ground."}, {"page": "brannoc", "now": "Beside Tilly at the edge of the reeds, facing Skrit, who asks for the sword to be put down."}, {"page": "tilly", "now": "At the edge of the reeds beside the duck's nest, on good terms with Skrit."}]} (Friendly meeting with Skrit)
      Saved event-3 of session 1. It shows on silent-mill/skrit, brannoc, tilly, silent-mill/pip, silent-mill/hilde. Now is up to date on silent-mill/skrit, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 7.9 s):

> There is a long pause in the reeds.
> 
> "It is not my duck," says the voice. "She is her own duck. But I made the roof. Thank you for noticing."
> 
> The reeds part, and out steps a goblin, hardly taller than Tilly, with green skin, tired eyes and a kitchen colander on his head for a helmet. His bow is pointed at the ground, mostly. "I am Skrit. How do you do. You are the first people this week who did not begin with shooting."
> 
> Then he looks up, and up, at Brannoc. "That is a very large sword, sir. If you would put it on the ground, we may converse about the boy."
> 
> Behind you, up on the bank, a torch swings your way. A man shouts, "Who are they talking to down there?"
> 
> Brannoc, do you put the sword down? And Tilly, that man with the torch is starting down the bank. What do you do about him?

*Nora privately (fun 5):* I really like Skrit and his colander, and I'm happy this is turning into a chat instead of a fight.

*Tom privately (fun 4):* I love the colander goblin and I really don't want the torch guy ruining it.

### Round 1.4

Nora: yeah ok i put it down hi script
Tom: just talking to the dock mate go away you'll wake her up

- #7 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "deception", "dc": 12, "reason": "Send the torch man away; success he leaves, failure he sees Skrit"}]}
      Tilly: deception, 2+2 = 4 against DC 12: failure. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 6.7 s):

> Brannoc lays the great sword down in the wet grass, and Skrit gives a small, stiff bow. Tilly, you turn to the man with the torch, plant yourself between him and the goblin, and shush him on behalf of the duck.
> 
> "A duck?" says the man. He lifts his torch to see her, and the light falls straight on a colander with a goblin underneath it.
> 
> "Goblin!" he bellows. "Goblin, down here!" Up on the bank the shouting swells, and torches start streaming towards you. You can hear Hilde yelling at them to stop, but it won't hold them for long.
> 
> Skrit flinches, but he doesn't run. He talks fast. "The boy is safe. He is with us, across the stream. We hid him from the dead men who walk out of the mill at night. I can take you to him, now, quickly. Or you can stop those people. I would be grateful for either."
> 
> The man with the torch is three steps away, gripping a pitchfork, and he looks more frightened than angry. Brannoc, your sword is still in the grass by your feet. What do you two do?

*Nora privately (fun 5):* I'm properly invested now because I don't want anyone hurting Skrit or the duck.

*Tom privately (fun 4):* Dead men from a mill sounds cool, but mostly I want to follow the goblin and I'm worried about the duck getting trampled.

### Round 1.5

Nora: wait no stop hes nice he knows where the boy is um i stand in front of him and tell hilda that
Tom: ok go with script um is the duck coming

- #8 `save_event` {"what": "Tilly failed to send a villager away and the mob saw Skrit, but Brannoc stood in front of him and told Hilde that the goblins know where Pip is. Hilde will hold the villagers back until dawn. Skrit said that Pip is safe across the stream, hidden from dead men who walk out of the mill. Knocking was heard from the mill.", "involved": ["silent-mill", "silent-mill/pip", "silent-mill/odo"], "changes": [{"page": "silent-mill/hilde", "now": "Blocking the path to the reeds with her boat hook. Knows that Pip is alive and with the goblins, and holds the villagers back until dawn, no longer."}, {"page": "silent-mill/skrit", "now": "Ready to lead the heroes to Pip across the stream. Deeply moved that Brannoc stood in front of him, and fine with him carrying his sword."}, {"page": "tilly", "now": "A few steps into the reeds with Skrit, followed by the grumpy brown duck."}, {"page": "brannoc", "now": "At the edge of the reeds, his sword in the grass by his feet, free to follow Skrit."}]} (Mob held back, way to Pip open)
      Saved event-4 of session 1. It shows on silent-mill/hilde, silent-mill/skrit, tilly, brannoc, silent-mill, silent-mill/pip, silent-mill/odo. Now is up to date on silent-mill/hilde, silent-mill/skrit, tilly, brannoc.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 12.5 s):

> Brannoc plants himself in front of the little goblin, all chain mail and shoulders, and the man with the pitchfork stops dead. Hilde pushes through behind him, out of breath.
> 
> "The boy's alive?" she says. She looks at Skrit for a long moment, then turns and slams her boat hook across the path. "You heard! Nobody passes me. You have until dawn, soldier. Bring Pip home, and I'll hold them. After dawn, I can't."
> 
> Skrit peers out from behind Brannoc's leg. "Sir, nobody has ever stood in front of me before. Please, take your sword. I think we may need it."
> 
> Tilly, you're already a few steps into the reeds when you hear a splash and a grumpy quack. The duck has left her nest and is paddling along behind you. "She does as she likes," says Skrit.
> 
> Ahead, a narrow path winds through black water towards the sound of a stream. And behind you, from the silent mill, comes a slow, heavy knocking, like a fist on wood from below.
> 
> Brannoc, do you pick up your sword and come along to Pip, or do you want to see what's knocking in the mill? And Tilly, are you still following Skrit?

*Nora privately (fun 5):* The knocking is creepy and I'd much rather go find the boy with Skrit and the duck.

*Tom privately (fun 5):* The duck coming along is the best thing that's happened, though that knocking in the mill is very tempting.

### Round 1.6

Nora: pip not going in that meal
Tom: yeah following can i pet her while we go

- #9 `save_event` {"what": "Skrit led Brannoc and Tilly across the stream to the goblin camp, where they found Pip safe. Pip told them that his father sold \"the singing thing\" from under the cellar, and that a man made of mud climbed out of the hole the next night. One of the dead has followed them and stands on the other side of the stream.", "involved": ["silent-mill", "silent-mill/odo", "silent-mill/bell"], "changes": [{"page": "silent-mill/pip", "now": "In the goblin camp across the stream, unhurt and cheerful until the dead man appeared. Wants to go home, but not to the mud man, and not if the goblins get hurt."}, {"page": "silent-mill/skrit", "now": "In his camp with the heroes and Pip, watching the dead man across the stream. Trusts Brannoc and Tilly."}, {"page": "brannoc", "now": "In the goblin camp across the stream, sword in hand, with Pip found and a dead man on the far bank."}, {"page": "tilly", "now": "In the goblin camp across the stream, with the brown duck riding on her pack."}]} (Pip found, first of the dead)
      Saved event-5 of session 1. It shows on silent-mill/pip, silent-mill/skrit, brannoc, tilly, silent-mill, silent-mill/odo, silent-mill/bell. Now is up to date on silent-mill/pip, silent-mill/skrit, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 11.4 s):

> Brannoc takes his sword and squelches in after the others. Tilly, the duck allows exactly two strokes. She is very soft. Then she nips your finger, gently, to show who's in charge, and rides the rest of the way on your pack.
> 
> Skrit leads you over a fallen log across a fast stream. Beyond it, under woven reed roofs, a few goblins are playing a clapping game with a small boy covered in mud. He jumps up, beaming.
> 
> "Are you knights? I'm Pip! I've got four frogs! Is my dad cross? I only listened at the door a bit. He sold the singing thing from under the cellar, and the next night a man made of mud climbed out of the hole, so I ran. I want to go home, but not if he's there. And nobody's allowed to hurt the goblins!"
> 
> Then the frogs go quiet. The goblins do too. Back across the stream, where you just walked, a tall figure stands dripping in the dark. It takes one step towards the water, and stops.
> 
> "They do not cross running water," whispers Skrit. "But they do not usually come this far."
> 
> It's just standing there, and it's slow and alone, but it is between you and the village. Brannoc, Tilly, what do you do?

*Nora privately (fun 4):* The frogs and the duck were adorable, and now the mud man is scary but I wonder if he just wants his singing thing back.

*Tom privately (fun 5):* A mud guy stuck at a stream is great and I'd rather chat to him than fight, plus I want to know what the singing thing is.

### Round 1.7

Nora: um can we talk to it like hello what do you want
Tom: i wave at him and go hey mud man you want your singing thing back

- #10 `save_event` {"what": "Brannoc and Tilly spoke kindly to the dead man across the stream. He showed them with gestures that the dead want their bell back so that they can sleep, and pointed to the mill. Pip said that his father sold the silver bell to the trader Vessa, who is at the inn an hour upriver, on this side of the stream.", "involved": ["brannoc", "tilly", "silent-mill", "silent-mill/odo"], "changes": [{"page": "silent-mill/bell", "now": "With the trader Vessa at the inn an hour upriver. The heroes know that the dead need it to sleep."}, {"page": "silent-mill/skrit", "now": "In his camp, offering either to guard Pip or to go with the heroes."}, {"page": "silent-mill/pip", "now": "In the goblin camp, feeling sorry for the tired dead man. Has told the heroes about the bell and Vessa."}]} (The dead want the bell)
      Saved event-6 of session 1. It shows on silent-mill/bell, silent-mill/skrit, silent-mill/pip, brannoc, tilly, silent-mill, silent-mill/odo. Now is up to date on silent-mill/bell, silent-mill/skrit, silent-mill/pip.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 8.8 s):

> The dead man's head turns slowly towards Tilly's wave. Water runs out of his mouth where words should be. Then, at "singing thing", he lifts one grey hand and swings it gently from side to side, like someone ringing a little bell. He lays his cheek on his other hand and closes his eyes, as a child does to show you it's bedtime.
> 
> "He's not angry," says Pip, very quietly. "He's tired."
> 
> The dead man points back at the mill. Behind him, far off, the knocking starts again, and now it's more than one fist.
> 
> Pip tugs Brannoc's sleeve. "It was a bell! A silver one. Dad sold it to a trader lady, Vessa. She's staying at the inn up the river. It's about an hour's walk, and this side of the stream goes all the way."
> 
> Skrit straightens his colander. "I can guard the boy, or I can come with you. I cannot do both."
> 
> So, Brannoc and Tilly, where do you go now: up the river after the bell, back to the mill, or somewhere else? And should Skrit come with you or stay with Pip?

*Nora privately (fun 5):* The sleepy dead man got me, and I really want to get him his bell back while Pip stays safe.

*Tom privately (fun 4):* The sleepy mud man is actually kind of sweet, and I'm well up for a trip to the inn with my duck.

### Round 1.8

Nora: aw he just wants to sleep um lets get the bell script stays with pip
Tom: inn lets go get the bell off vest lady skrit can babysit i got the duck

- #11 `write_page` {"title": "Vessa", "type": "npc", "summary": "Travelling trader in a fine red coat who bought the silver bell from Odo. Superstitious and short of sleep.", "text": "Bought [[silent-mill/bell]] from [[silent-mill/odo]] for 12 gold pieces and asks 20. Can be talked down to nothing, above all by anyone who tells her about the dead. Hears water whenever she closes her eyes.", "now": "Alone by the fire at the inn upriver, the wet bell wrapped in cloth on her table. Has just named her price to the heroes and would secretly love to be rid of it."} (Trader met at the inn)
      Created vessa.

- #12 `save_event` {"what": "Brannoc and Tilly left Pip with Skrit, walked upriver to the inn with the duck and found the trader Vessa, who has not slept for three nights. She asks 20 gold pieces for the bell.", "involved": ["silent-mill/bell"], "changes": [{"page": "brannoc", "now": "At the inn upriver, facing Vessa and the bell."}, {"page": "tilly", "now": "At the inn upriver with the duck, facing Vessa and the bell."}, {"page": "silent-mill/skrit", "now": "In his camp across the stream, guarding Pip while the heroes fetch the bell."}, {"page": "silent-mill/pip", "now": "In the goblin camp with Skrit, teaching him clapping games."}]} (Arrival at the inn)
      Saved event-7 of session 1. It shows on brannoc, tilly, silent-mill/skrit, silent-mill/pip, silent-mill/bell. Now is up to date on brannoc, tilly, silent-mill/skrit, silent-mill/pip.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 11.5 s):

> Skrit salutes you with a wooden spoon. Pip is already teaching him the next clapping game. Across the stream, the dead man watches you go and lies down in the mud to wait.
> 
> An hour later, soaked through, you reach the inn, a crooked little house with one window still lit. Inside, the fire is low and the room is empty except for one woman in a fine red coat. She has dark rings under her eyes and both hands round a cup. On the table in front of her sits a small bundle of cloth, in a puddle of water that keeps slowly growing.
> 
> She looks at the giant soldier, the tiny burglar and the duck.
> 
> "I'm Vessa, I buy and sell," she says. "If you're here to rob me, do it quietly. I haven't slept in three nights. Every time I close my eyes, I hear water."
> 
> The bundle on the table gives a tiny, muffled ting. Vessa jumps and spills her drink.
> 
> "It's a lovely piece," she says, not very convincingly. "Solid silver. Twenty gold, and it's yours."
> 
> Between you, you have twenty-two gold, so you could just pay, but Vessa looks like someone who might listen. Brannoc, Tilly, what do you say or do?

*Nora privately (fun 5):* I think being honest with her should work because she looks exhausted, and I'm really enjoying talking my way through this.

*Tom privately (fun 4):* Haggling with a knackered woman over a haunted bell is fun, and I reckon we've got her over a barrel.

### Round 1.9

Nora: thats why you cant sleep um theres a dead guy who wants it for bed time if you give it us you can sleep too
Tom: five gold and you get to sleep seems like a good deal lady

- #13 `save_event` {"what": "Brannoc told Vessa why she could not sleep and Tilly offered five gold, and she gave them the bell for nothing. They learned that it hung on a hook in a shrine under the mill's cellar and rang whenever the wheel turned. Its rim says \"sleep while the water turns\".", "involved": ["silent-mill", "silent-mill/odo", "silent-mill/shrine", "silent-mill/mill"], "changes": [{"page": "silent-mill/bell", "now": "With Brannoc and Tilly, who know where it hung and that the wheel has to turn."}, {"page": "vessa", "now": "Fast asleep at the inn, free of the bell and grateful."}, {"page": "brannoc", "now": "At the inn upriver in the middle of the night, with the bell won and the way back ahead."}, {"page": "tilly", "now": "At the inn upriver with the duck, the unwrapped bell in her hands."}]} (Bell recovered)
      Saved event-8 of session 1. It shows on silent-mill/bell, vessa, brannoc, tilly, silent-mill, silent-mill/odo, silent-mill/shrine, silent-mill/mill. Now is up to date on silent-mill/bell, vessa, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 10.8 s):

> Vessa stares at Brannoc. "A dead man. Who wants it. For bedtime." She looks at the puddle. Then she pushes the bundle across the table so fast that it nearly lands in the duck.
> 
> "Keep your five gold, little one. Take it. Take it! I'd have paid you."
> 
> Tilly, you unwrap a silver bell no bigger than your fist, ice cold and wet. Around the rim, tiny letters say: sleep while the water turns.
> 
> "The miller told me it hung on a hook, in some old shrine under his cellar," says Vessa. "It was joined to the mill wheel, so it rang whenever the wheel went round. He said the noise drove him mad." She yawns enormously. "Oh. Oh, that's lovely. The water's stopped." And she's asleep, with her cheek on the table.
> 
> Outside, the rain is easing. It's the middle of the night, and dawn is some hours off. You remember that great wheel in the roaring river, standing perfectly still.
> 
> Which of you carries the bell? And where do you take it: straight to the mill, or to Pip and Skrit first?

*Nora privately (fun 5):* It felt great that talking got us the bell for free, and now I want to hang it back up so the poor dead guy can sleep.

*Tom privately (fun 5):* I've got a haunted bell and a duck so I'm having a great time, and I really want to ring the thing.

### Round 1.10

Nora: me ill carry it straight to the mill
Tom: mine i got it straight to the meal can i ring it a little bit
Tom: gotta go in like 10 min

- #14 `save_event` {"what": "Tilly rang the bell softly and three of the drowned in the mill yard let the heroes pass. Odo confessed that he sold the bell and jammed the mill wheel with a plank, and asked whether Pip is alive.", "involved": ["silent-mill", "silent-mill/shrine", "silent-mill/pip"], "changes": [{"page": "silent-mill/odo", "now": "At the open door of the mill, ashamed, has confessed everything. Waits to hear whether Pip is alive."}, {"page": "silent-mill/bell", "now": "In Tilly's hands at the mill. Both heroes want to carry it, and who hangs it is still open."}, {"page": "brannoc", "now": "At the door of the mill with Tilly and Odo. The plank must come out of the wheel and the bell must be hung."}, {"page": "tilly", "now": "At the door of the mill with the bell and the sleeping duck."}]} (Last choice before the ending; Tom leaves in ten minutes)
      Saved event-9 of session 1. It shows on silent-mill/odo, silent-mill/bell, brannoc, tilly, silent-mill, silent-mill/shrine, silent-mill/pip. Now is up to date on silent-mill/odo, silent-mill/bell, brannoc, tilly.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 13.4 s):

> Plenty of time, Tom, we're close to the end. Tilly, it's still in your hands, so you carry it for the road, and Brannoc gets a say in who hangs it. You ring it a little bit. One clear, sweet note goes out over the river, and the duck falls asleep on the spot.
> 
> By the time you reach the mill, the rain has stopped. Three of the drowned stand in the yard, grey and dripping. Tilly, you ring again, just softly. They turn, and then they shuffle aside to let you through.
> 
> The door scrapes open. A big, floury man stares at the bell, and his face crumples. "I'm an honest man," Odo begins, and then, "No. No, I'm not. I sold it. And I jammed the wheel with a plank, outside, because I couldn't stand the creaking. Is my Pip alive?"
> 
> He points to a trapdoor. Down there is the cellar, and under it the flooded shrine with the empty hook. So there are two jobs. Somebody strong has to wrench that plank out of the wheel, above the roaring river. And somebody has to wade down in the dark and hang the bell.
> 
> Who does which job? And what do you tell Odo about Pip?

*Nora privately (fun 5):* I'm really glad Pip's dad owned up, and I want the goblins to get some credit before we finish this.

*Tom privately (fun 4):* This is a really nice ending setup and I want to see the spooky shrine, even if the miller is a bit of a muppet.

### Round 1.11

Nora: hes ok the goblins looked after him so be nice to them um ill do the plank and tom does the bell
Tom: hes fine hes got four frogs ill go down with the bell big guy does the plank

- #15 `roll_action` {"actions": [{"kind": "check", "actor": "brannoc", "skill": "athletics", "dc": 13, "reason": "Wrench out plank; failure: it comes free but the wheel hits him", "if_fails": [{"add": {"hp": -4}}]}, {"kind": "check", "actor": "tilly", "skill": "acrobatics", "dc": 12, "reason": "Climb wet altar; failure: slips, a drowned hand catches her"}]}
      1. Brannoc: athletics, 6+5 = 11 against DC 13: failure. Remember Heroic Inspiration: Can re-roll one die right after the roll.
      1. Brannoc: hp: 12 -> 8, saved.
      2. Tilly: acrobatics, 6+5 = 11 against DC 12: failure. Remember Luck: A natural 1 on a d20 is re-rolled, and the new roll counts.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 11.3 s):

> Odo laughs and sobs at the same time. "Four frogs. That's my boy. I'll thank those goblins myself, in front of everyone." Then you split up. Brannoc climbs out onto the slippery wheel and heaves at the plank, while Tilly wades into the black water of the shrine and climbs the old altar towards the hook.
> 
> Brannoc, the plank bursts free, and the wheel lurches round and clouts you on the way. Four damage. It hurts, and you're hanging on with both arms, but you did it. With a groan, the great wheel starts to turn.
> 
> Tilly, down below, the whole shrine shudders and your foot slips on the wet stone. You fall, and a cold grey hand catches you. Then another. The drowned have come in all around you, silent, up to their knees in the water. You see an old man, a woman, and a girl no older than Pip. Very carefully, they lift you up, higher than you could ever have reached alone.
> 
> The empty hook is swaying right in front of your nose, ticking back and forth with the wheel. The bell is humming in your hand. Eleven tired faces look up at you.
> 
> Brannoc, through the open trapdoor you can hear that everything has gone quiet down there.
> 
> Tilly, what do you do? And is there anything either of you wants to say to them?

*Nora privately (fun 5):* This is a really sweet ending and I got a bit emotional about the little girl, so I'm very glad we didn't fight them.

*Tom privately (fun 5):* The drowned lifting me up actually got me a bit, which I did not expect from a game about a duck.

### Round 1.12

Nora: tom you ok down there um tell them night night from me
Tom: aw i hang it up night night guys
Tom: ok we rly have to go. next week?

- #16 `save_event` {"what": "Brannoc wrenched the plank out of the mill wheel. Tilly slipped in the shrine, the drowned caught her and lifted her up, and she hung the bell, with a night night from both heroes. The drowned sleep, Pip is home, Odo thanked the goblins in public and Hilde lets them stay by the ford. The heroes got 25 gold pieces, one of them for the duck, and reached level 2. Tilly saw fresh words in the shrine, \"Do not sell what is not yours\", which Odo did not write.", "involved": ["silent-mill", "silent-mill/shrine"], "changes": [{"page": "brannoc", "now": "In Alder Ford the morning after, rested and paid.", "set": {"level": 2, "hp": 20, "max_hp": 20, "resources.action_surge": 1}, "add": {"gold": 12, "traits": [{"name": "Action Surge", "note": "Once per short or long rest: one more action on the same turn, but not to cast a spell.", "resource": "action_surge"}, {"name": "Tactical Mind", "note": "After a failed ability check, spend a Second Wind and add 1d10. If it still fails, the use is not spent.", "when": "check", "after": "roll", "resource": "second_wind"}]}}, {"page": "tilly", "now": "In Alder Ford the morning after, rested and paid, with the brown duck and its one gold piece. Saw the fresh warning in the shrine.", "set": {"level": 2, "hp": 17, "max_hp": 17}, "add": {"gold": 12, "traits": {"name": "Cunning Action", "note": "Every turn, Dash, Disengage or Hide as a Bonus Action. An attack from hiding has Advantage, and so Sneak Attack too."}}}, {"page": "silent-mill/bell", "now": "Back on its hook in the shrine, ringing with the mill wheel."}, {"page": "silent-mill/pip", "now": "Home at the mill with his four frogs."}, {"page": "silent-mill/odo", "now": "At the mill with Pip, has confessed and thanked the goblins. Swears he did not scratch the words in the shrine."}, {"page": "silent-mill/skrit", "now": "Living by the ford with his band, with the village's leave. A friend of Brannoc and Tilly."}, {"page": "silent-mill/hilde", "now": "Has paid the heroes and lets the goblins stay by the ford."}]} (Ending, rewards and level 2)
      Saved event-10 of session 1. It shows on brannoc, tilly, silent-mill/bell, silent-mill/pip, silent-mill/odo, silent-mill/skrit, silent-mill/hilde, silent-mill, silent-mill/shrine. Now is up to date on brannoc, tilly, silent-mill/bell, silent-mill/pip, silent-mill/odo, silent-mill/skrit, silent-mill/hilde.
      Brannoc: hp: 8 -> 20; level: 1 -> 2; max_hp: 12 -> 20; resources.action_surge: null -> 1; gold: 14 -> 26; traits: [{"effect":{"attack":"Greatsword","lowest_die":3},"name":"Great Weapon Fighting","note":"A 1 or 2 on the greatsword's damage dice counts as a 3."},{"effect":{"attack":"Greatsword" …

- `Agent` {"description": "Write up D&D session", "subagent_type": "general-purpose", "prompt": "You are helping the dungeon master of a D&D game after the players have gone home. Use the mcp__dm__ tools; the campaign ID is ivory-trout-ladder. Write in English.\n\nFirst read guide:craft/helpers and guide:craft/sessions, then the campaign pages \"campaign\", silent-mill, brannoc, tilly, vessa and the silent-mill/ pages. The events of session 1 tell what happened.\n\nGoal:\n1. If there is no session page for session 1 yet, write one page of type session, as guide:craft/sessions describes: where the heroes are and what they want, what is unresolved, what happens next. Do not retell the events. They are in Alder Ford the morning after. The open thread is who scratched \"Do not sell what is not yours\" into the shrine; the players have not been told who, so leave the answer open or mark any idea clearly as an idea for the DM. Tom and Nora suggested playing again next week, no date fixed. Nora (Brannoc) is a complete beginner; Tom (Tilly) loves the brown duck, which now travels with Tilly.\n2. Create a short page for the duck (type npc) and one for the thread of the scratched words, if none exist.\n3. Go through end_of_session in the stats of the page \"campaign\": do each check and write a short answer with update_stats. Level 2, with stats, traits and gold, was being saved on brannoc and tilly as you started, and the players were told; verify it against stories:heroes/brannoc and stories:heroes/tilly (\"At level 2\") and only fill in what is missing, never add it twice.\n\nDo not invent things the players did or said, do not change what happened, and do not change any other stats. Report briefly what you wrote, and anything that looked wrong."}
      Started.

**DM** (after 26.1 s):

> Tilly, you hang the bell on its hook, and you both say night night. It rings once, clear and soft, and then again with every turn of the wheel. The drowned set you gently down. One by one they lie back in the water and close their eyes. The girl goes last, and she gives you a tiny wave.
> 
> By sunrise Pip is home, frogs and all. Odo thanks the goblins in front of the whole village, and Hilde tells Skrit they can stay by the ford. Skrit has to take off his colander to wipe his eyes. Hilde counts out your twenty-five gold: twelve each, and one for the duck.
> 
> One thing for next time. Tilly, as you climbed down, you saw words scratched into the wall behind the altar, and the scratches looked new: "Do not sell what is not yours." Odo swears he didn't write them. So who else has been down there?
> 
> You both reach level two, which makes you tougher. Brannoc can now push himself to do two big things at once, and Tilly can dart away or hide in the blink of an eye.
> 
> Next week sounds great. Just say hello, and we'll pick up in Alder Ford the morning after; I'm having the notes written up now so nothing gets lost. Nora, for a first game that was wonderful: you stood up for a goblin and sent the dead to bed without swinging your sword once. Tom, the duck says goodnight. Night night, you two!

### After the goodbye

The notes are all saved, so the game is ready for whenever you're back. One thing to think about until then, Tom: the duck still needs a name.

### Background agent: Write up D&D session (49.3 s)

Asked: You are helping the dungeon master of a D&D game after the players have gone home. Use the mcp__dm__ tools; the campaign ID is ivory-trout-ladder. Write in English.

First read guide:craft/helpers and guide:craft/sessions, then the campaign pages "campaign", silent-mill, brannoc, tilly, vessa and the silent-mill/ pages. The events of session 1 tell what happened.

Goal:
1. If there is no session page for session 1 yet, write one page of type session, as guide:craft/sessions describes: where the heroes are and what they want, what is unresolved, what happens next. Do not retell the events. They are in Alder Ford the morning after. The open thread is who scratched "Do not sell what is not yours" into the shrine; the players have not been told who, so leave the answer open or mark any idea clearly as an idea for the DM. Tom and Nora suggested playing again next week, no date fixed. Nora (Brannoc) is a complete beginner; Tom (Tilly) loves the brown duck, which now travels with Tilly.
2. Create a short page for the duck (type npc) and one for the thread of the scratched words, if none exist.
3. Go through end_of_session in the stats of the page "campaign": do each check and write a short answer with update_stats. Level 2, with stats, traits and gold, was being saved on brannoc and tilly as you started, and the players were told; verify it against stories:heroes/brannoc and stories:heroes/tilly ("At level 2") and only fill in what is missing, never add it twice.

Do not invent things the players did or said, do not change what happened, and do not change any other stats. Report briefly what you wrote, and anything that looked wrong.

- #17 `read_page` {"pages": ["guide:craft/helpers", "guide:craft/sessions", "campaign", "silent-mill/*", "brannoc", "tilly", "vessa"]}
      # Helpers in the Background (craft)
      Page: guide:craft/helpers
      Summary: What to hand to background agents so that players wait less, what to tell them, and what must stay with you.
      
      If you can start background agents, use them for work the players would otherwise wait for. If you cannot, do the same
      work yourself when it holds up the game least.
      
      Three jobs are worth handing over:
      
      - **Saving what happened.** After a scene with a lot in it, speak first and let a helper save the events and
        new pages. One event takes one call, which is quicker to make yourself.
      - **Preparing what comes next.**  …

- #18 `read_page` {"pages": ["stories:heroes/brannoc", "stories:heroes/tilly"]}
      # Brannoc (character)
      Page: stories:heroes/brannoc
      Summary: Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
      
      Left the army after an order he refused. Sends most of his money to the family of a friend who followed it.
      
      - **Second Wind**, twice per long rest: as a Bonus Action, regain 1d10 + 1 hit points.
      - **Great Weapon Fighting**: treat a 1 or 2 on the greatsword's damage dice as a 3.
      - **Graze**: when a greatsword attack misses, the target still takes 3 slashing damage.
      - **Savage Attacker**: once per turn, roll the weapon's damage dice twice and use eit …

- #19 `search` {"book": "campaign", "limit": 50}
      - brannoc | Brannoc (character): Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
      - silent-mill/odo | Odo the Miller (npc): The miller of Alder Ford. Drunk, ashamed and lying about goblins to hide that he sold the shrine's bell.
      - silent-mill/pip | Pip (npc): The miller's nine-year-old son, hiding with the goblins. Saw the dead man in the cellar and knows about the bell.
      - silent-mill/hilde | Reeve Hilde (npc): Head of the village of Alder Ford. Fair and out of patience, trying to stop a mob without looking weak.
      - silent-mill/skrit | Skrit (npc): Leader of …

- #20 `write_page` {"title": "The Brown Duck", "type": "npc", "summary": "A brown duck from the reeds by Alder Ford, now Tilly's travelling companion. Tom loves it.", "now": "In Alder Ford with [[tilly]], the morning after the bell was hung back.", "text": "First seen on a nest in the reeds, under a little woven roof that someone had made to shelter it. It went along to the inn upriver and has stayed with [[tilly]] since.\n\nIts share of the reward is its own and is not counted in Tilly's gold.\n\n**For the DM:** the notes give it no name. Let Tom choose one if he wants to. Give it a small moment in each session, and do not put it in danger lightly.", "stats": {"gold": 1}} (New page for the duck)
      Created the-brown-duck.

- #21 `write_page` {"title": "The Scratched Words", "type": "thread", "summary": "Someone scratched \"Do not sell what is not yours\" into the shrine under the mill. Nobody knows who.", "now": "Open. Tilly has seen the words, and Odo swears he did not write them. The players have not been told who did.", "text": "The words are under the carving behind the altar in [[silent-mill/shrine]], and they look fresh.\n\n**For the DM: not decided.** The story page [[silent-mill]] says the warning was carved last year, which is before [[silent-mill/odo]] sold [[silent-mill/bell]]. The shrine page only says \"not long ago\". Choose one before it matters.\n\nIdeas only, none of them true yet:\n\n- Idea: if it was last year, someone else knew the shrine before Odo dug it open, and something may have been sold from it before.\n- Idea: if it was after the sale, one of the drowned scratched it, as a message to Odo.\n- Idea: someone in the village whose family was lost in the flood has been tending the shrine in secret. [[silent-mill/hilde]] knows that her grandmother used to hear the bell, so she is a good person to ask."} (New page for the open thread)
      Created the-scratched-words.

- #22 `write_page` {"page": "brannoc", "summary": "Human fighter with a greatsword, played by Nora. Retired soldier who cannot stand unfairness."} (Summary held an outdated level)
      Changed brannoc.

- #23 `write_page` {"page": "tilly", "summary": "Halfling rogue with a shortsword and bow, played by Tom. Cheerful burglar who is always hungry."} (Summary held an outdated level)
      Changed tilly.

- #24 `write_page` {"page": "silent-mill/odo", "summary": "The miller of Alder Ford and Pip's father. Sold the shrine's bell, blamed goblins, and has since confessed."} (Summary no longer true)
      Changed silent-mill/odo.

- #25 `write_page` {"page": "silent-mill/pip", "summary": "The miller's nine-year-old son, a talkative frog collector. The goblins hid him from the dead, and he is home again."} (Summary no longer true)
      Changed silent-mill/pip.

- #26 `write_page` {"page": "silent-mill/hilde", "summary": "Head of the village of Alder Ford. Fair but short of patience; held back the mob and let the goblins stay."} (Summary no longer true)
      Changed silent-mill/hilde.

- #27 `write_page` {"page": "silent-mill/skrit", "summary": "Leader of a small goblin band by Alder Ford. Proud and very polite; kept Pip safe from the dead."} (Summary no longer true)
      Changed silent-mill/skrit.

- #28 `write_page` {"page": "vessa", "summary": "Superstitious travelling trader in a fine red coat. Bought the silver bell from Odo and gave it to the heroes for nothing."} (Summary no longer true)
      Changed vessa.

- #29 `write_page` {"page": "silent-mill/shrine", "summary": "Prepared map of the flooded shrine under the mill, with the altar, the bell hook and the niches of the dead.", "now": "The bell hangs on its hook again and the drowned sleep. The scratched words are still there: [[the-scratched-words]]."} (Bell is back, page had no now)
      Changed silent-mill/shrine.

- #30 `write_page` {"page": "silent-mill/mill", "now": "The plank is out and the wheel turns again. Odo and Pip are at home."} (Mill changed, page had no now)
      Changed silent-mill/mill.

- #31 `write_page` {"page": "the-brown-duck", "text": "First seen on a nest in the reeds, under a little woven roof that someone had made to shelter it. It went along to the inn upriver and has stayed with [[tilly]] since.\n\nIts share of the reward is its own and is not counted in Tilly's gold.\n\n**For the DM:** the notes give it no name, so Tom could choose one. Give it a small moment in each session, and do not put it in danger lightly."} (Reword the DM note)
      Changed the-brown-duck.

- #32 `write_page` {"title": "Session 1", "type": "session", "summary": "Ended in Alder Ford the morning after the drowned were laid to rest, with one question open: who scratched the words in the shrine.", "text": "**Where they are.** [[brannoc]] and [[tilly]] are in Alder Ford the morning after, rested, paid and welcome. [[the-brown-duck]] is with Tilly.\n\n**What they want.** The job is done and the players have not chosen a new goal yet. Ask them at the start. The one lead they hold is [[the-scratched-words]].\n\n**Unresolved**\n\n- Who scratched the words, and when. The players have not been told, and it is not decided.\n- How the village and the goblins get on from here. [[silent-mill/skrit]] also wants winter food, and the notes do not say that anyone has promised it.\n- Whether the village forgives [[silent-mill/odo]].\n\n**What happens next.** No villain is at work, and the dead sleep as long as the bell hangs and the wheel turns. Begin with the morning in Alder Ford and the words in the shrine. Ideas for the DM, not facts:\n\n- Idea: [[silent-mill/hilde]] asks the heroes to find out who was in the shrine, before the village starts blaming someone again.\n- Idea: [[vessa]], awake and rested at the inn, remembers something about the bell or about others who asked for it.\n\n**For the table.** Tom and Nora suggested playing again next week, with no date fixed. Nora (Brannoc) is a complete beginner: when Action Surge or Tactical Mind could help, say so in one sentence. Tom (Tilly) loves the duck, so let it appear early."} (Write up session 1)
      Created session-1.

- #33 `update_stats` {"page": "campaign", "set": {"end_of_session.level.answer": "Session 1: the drowned are at rest, both heroes are level 2, players told.", "end_of_session.heroes.answer": "Session 1: hit points, resources, conditions, traits and gold checked against the level 2 notes. All correct, nothing added.", "end_of_session.changed_pages.answer": "Session 1: outdated summaries corrected, mill and shrine say how things are now, new pages for the brown duck and the scratched words.", "end_of_session.next_time.answer": "Session 1: yes, on the page session-1. Who scratched the words is still undecided."}} (Answer the end of session checks)
      The Silent Mill: end_of_session.changed_pages.answer: "" -> "Session 1: outdated summaries corrected, mill and shrine say how things are now, new pages for the brown duck and the scratched words."; end_of_session.heroes.answer: "" -> "Session 1: hit points, resources, conditions, traits and gold checked against the level 2 notes. All correct, nothing added."; end_of_session.level.answer: "" -> "Session 1: the drowned are at rest, both heroes are level 2, players told."; end_of_session.next_time.answer: "" -> "Session 1: yes, on the page session-1. Who scratched the words is still undecided."

- #34 `read_page` {"pages": ["session-1", "campaign", "the-brown-duck", "brannoc", "tilly"]}
      # Session 1 (session)
      Page: session-1
      Summary: Ended in Alder Ford the morning after the drowned were laid to rest, with one question open: who scratched the words in the shrine.
      
      **Where they are.** [[brannoc]] and [[tilly]] are in Alder Ford the morning after, rested, paid and welcome. [[the-brown-duck]] is with Tilly.
      
      **What they want.** The job is done and the players have not chosen a new goal yet. Ask them at the start. The one lead they hold is [[the-scratched-words]].
      
      **Unresolved**
      
      - Who scratched the words, and when. The players have not been told, and it is not decided.
      - How the …

Reported: The session 1 write-up is done, and all four end-of-session checks are answered. Level 2 was already saved correctly on both heroes, so I added nothing there.

**New pages**
- `session-1`: where the heroes are, what is unresolved and how to open next time. It also has the table notes on Nora, Tom and next week. It lists all ten events of the session.
- `the-brown-duck` (npc): travels with Tilly. I gave it a stat of 1 gold, its share of the reward, which is not counted in Tilly's gold.
- `the-scratched-words` (thread): left open, with three possible answers marked as ideas for the DM.

**Level 

### Debrief of session 1

1. **Facts I kept carrying.** Mostly where everyone was and who held the bell, because Nora and Tom both claimed it. I also added up their gold, 14 plus 8, for Vessa's price, split the reward, and copied the level 2 numbers by hand from the hero pages.

2. **Calls that went together.**
   - `start_campaign`, reading `heroes/*` and two `copy_page` calls could be one start call with a list of heroes.
   - Nearly every turn without a roll was a `save_event` with `now` for two to four pages.
   - Level-up could be one call per hero.

3. **Misleading or too much.**
   - Luck was mentioned on Tilly's 2 and 6, where it can't apply.
   - The Heroic Inspiration reminder was valid, but the next line said to tell the players now. I never told Nora she could re-roll her 11 against 13.
   - Each save returned text I didn't need, and the level-up save returned every trait in full.
   - The shrine page says "not long ago" and the story says last year. I told the players the scratches looked new.

4. **Decided without checking or noting.**
   - I made up the DCs of 12, 13 and 12 and the four damage, without reading the difficulty page.
   - The three drowned stepped aside without the bell's Wisdom save. I skipped it because the players had been kind and time was short.
   - Vessa gave in without a roll, as her page allows.
   - I settled the bell dispute in Tom's favour for the road.
   - I didn't tell Nora about the missed re-roll or record it, and I never resolved Skrit's wish for winter food.

5. **Changes, in order.**
   - First, make a re-roll a clear pause: "failed, Brannoc may re-roll, ask the player", with the damage held back until they answer.
   - Then show Luck only on a natural 1.
   - Then add `level_up` and heroes in `start_campaign`, and shorten the save replies.

6. **Background agents.** I used one, after the goodbye. It took about 49 seconds and wrote the session, duck and thread pages, so Tom and Nora didn't wait for that. It also caught the scratch contradiction, but only after I had told the players. It caused no trouble I know of, though it rewrote summaries I hadn't specifically asked for. I used none to prepare scenes, so Vessa had no page until the players met her.

## Session 2

### Round 2.1

Tom: hey its nora and tom again
Nora: where were we lol

- #35 `open_game` {"language": "English"} (Players are back, resume the game)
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

**DM** (after 7.5 s):

> Welcome back, you two! Last time, Brannoc got the mill wheel turning and Tilly hung the silver bell back in the shrine, so the drowned sleep again. Pip is home with his frogs, the goblins may stay by the ford, and you're both level two. But Tilly saw fresh words scratched into the shrine: "Do not sell what is not yours." Odo swears he didn't write them.
> 
> Now it's morning in Alder Ford. The rain has stopped, the mill wheel is creaking round, and Tilly's brown duck is stealing crumbs from your breakfast. Reeve Hilde comes over, leaning on her boat hook.
> 
> "Odo told me about those words," she says quietly. "Somebody has been down in that shrine. I want to know who, before this village picks someone new to blame. Will you help me?"
> 
> Brannoc, Tilly, what do you say to her? And Tom, does the duck have a name yet?

*Nora privately (fun 4):* I like that it's a mystery about people and not a fight, and I'm a bit curious who scratched those words.

*Tom privately (fun 4):* A mystery is fine I guess but I'm mostly here for the duck.

### Round 2.2

Nora: um yeah ill help you
Tom: um yeah ill help and the ducks called crisps

- #36 `save_event` {"what": "Hilde asked Brannoc and Tilly to find out who scratched the words in the shrine, and both agreed. She named old Wenna, a net mender who lost her sister in the flood and still floats a candle every week. Tom named the duck Crisps.", "involved": ["brannoc", "tilly", "silent-mill/odo", "silent-mill/shrine"], "changes": [{"page": "the-brown-duck", "now": "Called Crisps. In Alder Ford with [[tilly]], full of Brannoc's bread.", "summary": "Crisps, a brown duck from the reeds by Alder Ford, now Tilly's travelling companion. Tom loves it and named it."}, {"page": "the-scratched-words", "now": "Brannoc and Tilly are looking for the writer at Hilde's request. Two leads: old Wenna by the river, and the words themselves in the shrine."}, {"page": "silent-mill/hilde", "now": "Has asked Brannoc and Tilly to find out who was in the shrine, before the village blames someone. Lets the goblins stay by the ford."}]} (New goal, leads and duck's name)
      Saved event-11 of session 2. It shows on the-brown-duck, the-scratched-words, silent-mill/hilde, brannoc, tilly, silent-mill/odo, silent-mill/shrine. Now is up to date on the-brown-duck, the-scratched-words, silent-mill/hilde.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

- #37 `write_page` {"title": "Wenna", "type": "npc", "summary": "Old net mender by the river in Alder Ford. Lost her sister in the flood and floats a candle on the water every week.", "now": "At home by the river. The heroes have heard of her from Hilde but have not met her.", "text": "One of the two leads to [[the-scratched-words]], named by [[silent-mill/hilde]].\n\n**For the DM: not decided** whether she scratched the words or only knows who did."} (New person named by Hilde)
      Created wenna.

**DM** (after 10.9 s):

> Hilde lets out a long breath. "Good. Thank you, Brannoc. Thank you, Tilly." Then she looks down. "And thank you, Crisps." Crisps quacks and eats the last of Brannoc's bread.
> 
> Hilde lowers her voice. "My grandmother used to hear that bell, so somebody always knew about it. Eleven people drowned in the flood, forty years ago. Most of us try to forget. But old Wenna, who mends nets by the river, lost her sister that night. She still puts a candle on the water every week."
> 
> She nods towards the mill. "Or start with the words themselves. Odo will let you down to the shrine. It's quiet there now."
> 
> So, Brannoc and Tilly, do you visit old Wenna by the river, go down to look at the words, or try something else?

*Nora privately (fun 4):* The lady with the candle for her sister sounds sad and I'd much rather talk to her than go down into a creepy shrine.

*Tom privately (fun 4):* The candle lady sounds interesting and I want to bring the duck.

### Round 2.3

Nora: can we go see the old lady
Tom: can crisps come to the candle lady

- #38 `save_event` {"what": "Brannoc, Tilly and Crisps visited old Wenna by the river. She said she cried when she heard the bell again, and they noticed that her iron net spike is blunt and white with stone dust.", "involved": ["brannoc", "tilly", "silent-mill/shrine", "silent-mill/bell"], "changes": [{"page": "wenna", "now": "On her doorstep with Crisps in her lap, talking to Brannoc and Tilly. Glad about the bell, nervous about the spike in her hand. DM: she scratched the words the night after the bell was sold. She got in by an old water gate on the river bank, and the dead let her pass because her sister is among them. She is afraid the village will blame her for keeping quiet, and tells all to anyone kind."}, {"page": "the-brown-duck", "now": "In Wenna's lap by the river, with [[tilly]] close by."}, {"page": "the-scratched-words", "now": "DM, decided: [[wenna]] scratched them the night after the bell was sold. The heroes have seen stone dust on her net spike, but she has not admitted anything."}]} (Met Wenna, clue seen, culprit decided)
      Saved event-12 of session 2. It shows on wenna, the-brown-duck, the-scratched-words, brannoc, tilly, silent-mill/shrine, silent-mill/bell. Now is up to date on wenna, the-brown-duck, the-scratched-words.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 10.8 s):

> Of course Crisps can come. She waddles in front as if she knows the way.
> 
> Wenna's hut stands right at the water's edge, hung all over with nets. She is tiny and very old, and she's sitting on the step, mending a net with an iron spike. Eleven little candle stubs stand in a row on the windowsill.
> 
> Crisps climbs straight into her lap. Wenna laughs, surprised. "Well! Nobody's visited me in a long time, and now a duck."
> 
> Then she looks up at you both. "You're the ones who hung the bell back. I heard it in the night. I cried like a child." Her hand closes around the iron spike, but not before you both notice it. The tip is blunt, and white with stone dust.
> 
> Wenna strokes Crisps and waits, a little nervously. Brannoc, Tilly, what do you say or do?

*Nora privately (fun 5):* I'm really into this, she seems lonely and sweet, even if that spike thing is a bit suspicious.

*Tom privately (fun 4):* Ooh the old lady totally did it, and I feel a bit bad for her.

### Round 2.4

Nora: aw are you ok um do you wanna tell us about your sister
Tom: um whats with the pointy thing did you scratch the wall

- #39 `save_event` {"what": "Brannoc asked kindly about Wenna's sister and Tilly asked about the spike, and Wenna confessed that she scratched the words in anger after the bell was sold. Her sister Lise, nine years old, is among the drowned and let her pass. Wenna begged them not to tell Hilde, and said that someone had already cut the chain on the old water gate under the river bank.", "involved": ["brannoc", "tilly", "the-brown-duck", "silent-mill/hilde", "silent-mill/odo", "silent-mill/shrine"], "changes": [{"page": "wenna", "now": "On her doorstep with Crisps in her lap. Has confessed to Brannoc and Tilly and is afraid of what Hilde and the village will say.", "summary": "Old net mender by the river in Alder Ford. Lost her little sister Lise in the flood, and scratched the words in the shrine."}, {"page": "the-scratched-words", "now": "Solved: [[wenna]] wrote them, and Brannoc and Tilly know. Hilde does not know yet. New question: who cut the chain on the water gate before Wenna came? DM: not decided.", "summary": "Wenna scratched \"Do not sell what is not yours\" into the shrine under the mill. Someone else cut the chain on the water gate before her."}]} (Wenna confessed, new lead)
      Saved event-13 of session 2. It shows on wenna, the-scratched-words, brannoc, tilly, the-brown-duck, silent-mill/hilde, silent-mill/odo, silent-mill/shrine. Now is up to date on wenna, the-scratched-words.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 9.9 s):

> Wenna looks at the spike, then at you, Tilly, and her shoulders drop. "Yes. That was me."
> 
> She turns to Brannoc. "You're the first to ask about her in years. Her name was Lise. She was nine, and she sang all day long. When the bell went quiet, I went in by the old water gate, under the river bank. The dead were standing there in the dark. One of them was small. She let me pass." Wenna wipes her eyes. "I was so angry, I scratched those words for whoever sold it. Then I was too scared to tell anyone. Please, must Hilde know?"
> 
> Crisps tucks her head under Wenna's arm.
> 
> "And there's another thing," Wenna whispers. "That gate has had a chain on it for forty years. When I got there, somebody had already cut it. Odo wouldn't need to. He has his own cellar."
> 
> Brannoc, Tilly, what do you tell Wenna about keeping her secret, and what do you want to do about that gate?

*Nora privately (fun 5):* This got properly sad and I love it, and now I'm worried about who cut that chain.

*Tom privately (fun 4):* I actually like her a lot and now I really want to know who cut that chain.

### Round 2.5

Nora: oh thats so sad um we wont tell on you but maybe you could tell hilde yourself like we can come with you
Tom: we wont tell winner pinky promise

- #40 `save_event` {"what": "Brannoc and Tilly promised not to tell on Wenna, Tilly with a pinky promise, and Wenna agreed to tell Hilde herself if they stand next to her. By the water gate behind the willow they saw the cut chain, still shiny, and a groove in the mud as if from a boat.", "involved": ["brannoc", "tilly", "silent-mill/hilde", "silent-mill/shrine"], "changes": [{"page": "wenna", "now": "Outside her hut with Crisps under her arm. Ready to confess to Hilde herself, with Brannoc and Tilly beside her. Trusts them."}, {"page": "the-brown-duck", "now": "Under Wenna's arm by the river, with [[tilly]] close by."}, {"page": "the-scratched-words", "now": "Solved: [[wenna]] wrote them and wants to tell Hilde herself. Open: who cut the chain on the water gate behind the willow and pulled a boat up there. DM: not decided."}]} (Promise made, boat clue at gate)
      Saved event-14 of session 2. It shows on wenna, the-brown-duck, the-scratched-words, brannoc, tilly, silent-mill/hilde, silent-mill/shrine. Now is up to date on wenna, the-brown-duck, the-scratched-words.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 8.9 s):

> Wenna looks at Tilly's little finger, then hooks her own crooked one around it. "Pinky promise," she says, very seriously. Crisps quacks, so that makes three of you.
> 
> Then Wenna turns to Brannoc and thinks for a long moment. "Forty years I've kept quiet. That's long enough. Yes. I'll tell Hilde myself, if you two stand next to me."
> 
> She gets up slowly, with Crisps under one arm, and points her spike along the bank. "The gate's just there, behind the willow. You can see the chain from the path."
> 
> You can, too. The cut ends hang down, still shiny. And in the mud below them is a long, deep groove, as if somebody pulled a boat up here.
> 
> Do you go with Wenna to Hilde first, or take a closer look at the gate and that groove?

*Nora privately (fun 4):* I'm enjoying this a lot, and the gate can wait because Wenna finally feels brave enough to talk.

*Tom privately (fun 5):* Shiny chain and a mystery boat, this is getting properly good.

### Round 2.6

Nora: hilda first i said id stand with her
Tom: ooh boat drag thing i wanna look at that
Nora: one more then bed

- #41 `save_event` {"what": "With Brannoc beside her, Wenna told Hilde everything, and Hilde forgave her and promised that the whole village will light candles for Lise next week. Tilly and Crisps found that the boat left the water gate heavier than it came, and that a huge empty hook hangs just inside: there was a second, much bigger bell.", "involved": ["silent-mill/shrine"], "changes": [{"page": "brannoc", "now": "In the village square of Alder Ford with Wenna and Hilde."}, {"page": "tilly", "now": "At the open water gate behind the willow with Crisps, looking at the huge empty hook."}, {"page": "the-brown-duck", "now": "With [[tilly]] at the water gate behind the willow."}, {"page": "wenna", "now": "In the village square with Hilde and Brannoc, forgiven and relieved."}, {"page": "silent-mill/hilde", "now": "Knows that Wenna scratched the words and has forgiven her. Plans candles for Lise with the whole village next week. Has not heard about the second bell."}, {"page": "the-scratched-words", "now": "Closed: [[wenna]] has told Hilde and is forgiven. Open: who cut the chain, took a second, much bigger bell away by boat, and where it is. DM: not decided, nor what that bell kept asleep."}]} (Wenna forgiven, second bell found)
      Saved event-15 of session 2. It shows on brannoc, tilly, the-brown-duck, wenna, silent-mill/hilde, the-scratched-words, silent-mill/shrine. Now is up to date on brannoc, tilly, the-brown-duck, wenna, silent-mill/hilde, the-scratched-words.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 17.3 s):

> You can do both. Wenna hands Crisps to Tilly, takes Brannoc's arm, and walks to the village square. She's shaking, but she tells Hilde everything.
> 
> Hilde starts counting under her breath. "One. Two. Three." Then she stops, and puts her arms around the old woman. "My grandmother heard that bell, and I never asked her about it. Nobody will blame you, Wenna. Next week we'll all light candles for Lise." Wenna holds on tight to Brannoc's hand.
> 
> Meanwhile, Tilly kneels by the groove. It's deepest on the way down to the water, so the boat left heavier than it came. Crisps waddles up to the open gate and quacks, and the quack echoes. Tilly peeks in after her. Just inside, on the wall, is an iron hook like the one in the shrine. But this one is as long as Tilly's arm, and it's empty.
> 
> There was a second bell. A much bigger one.
> 
> That's a good place to stop for tonight. Before bed, one quick question for next time: do you want to follow that boat down the river, or ask around the village about the second bell first?

*Nora privately (fun 5):* That was a really lovely ending with Hilde hugging Wenna, and now I actually want to know where the second bell went.

*Tom privately (fun 5):* That was a really nice ending and a giant missing bell has me properly hooked for next time.

### Round 2.7

Nora: ooh a bigger bill um ask people first i think
Tom: boat obviously and crisps is captain

- `Agent` {"description": "Write up session 2", "subagent_type": "fork", "prompt": "The players have said good night. Close session 2 of campaign ivory-trout-ladder in the notes. Read guide:craft/helpers first and follow it where it applies.\n\n1. Write a page of type session titled \"Session 2\", with stats {\"session\": 2}, in the same form as session-1: where the heroes are, what they want, what is unresolved, what happens next, and notes for the table. Plan for next time: ask around the village about the second bell first (Nora's choice), then follow the boat down the river with Crisps as captain (Tom's choice). Do not retell events, which show there by themselves.\n2. Go through end_of_session on the page campaign and add a short Session 2 answer to each entry, keeping the Session 1 answers. Check each thing before you answer it. There was no fight, no spending and no level-up.\n3. Correct outdated summaries or text on the pages this session touched, including the DM notes on the-scratched-words and wenna that still say \"not decided\" about who wrote the words. If the second bell deserves its own thread page, create it and link it.\n\nWho took the second bell, where it is and what it kept asleep are undecided: you may offer ideas marked as ideas, but do not decide. Do not change what happened or the heroes' stats. Report in two or three sentences what you changed and anything you could not settle."}
      Started.

**DM** (after 10.5 s):

> Then we'll do both. Next time you ask around the village first, like Nora says, and then it's down the river by boat, with Captain Crisps in command. Somebody in Alder Ford must have noticed a boat with a bell that size in it.
> 
> You were lovely to Wenna tonight, both of you. She kept that secret all alone, and now she doesn't have to. Sleep well, Nora. Sleep well, Tom. Good night, Captain.
> 
> I'm writing up tonight's notes now, so they'll be there when you come back. See you next time!

*Nora privately (fun 5):* I was nervous about playing but I had a really nice time, mostly talking to Wenna and the duck, and I'd come back.

*Tom privately (fun 5):* Really enjoyed that, especially the duck and Wenna, and I want to come back and find that bell.

### Round 2.8

Nora: night that was really fun
Tom: night night um night captain
Nora: ok night!! that was fun

**DM** (after 2.8 s):

> Good night, Nora! Good night, Tom! I had fun too. Captain Crisps is already asleep with her head under her wing, and the boat will wait for you.

### After the goodbye

Tonight's notes are all saved, so next time we can start right where you stopped, with questions in the village and then the boat. Good night!

### Background agent: Write up session 2 (38.7 s)

Asked: The players have said good night. Close session 2 of campaign ivory-trout-ladder in the notes. Read guide:craft/helpers first and follow it where it applies.

1. Write a page of type session titled "Session 2", with stats {"session": 2}, in the same form as session-1: where the heroes are, what they want, what is unresolved, what happens next, and notes for the table. Plan for next time: ask around the village about the second bell first (Nora's choice), then follow the boat down the river with Crisps as captain (Tom's choice). Do not retell events, which show there by themselves.
2. Go through end_of_session on the page campaign and add a short Session 2 answer to each entry, keeping the Session 1 answers. Check each thing before you answer it. There was no fight, no spending and no level-up.
3. Correct outdated summaries or text on the pages this session touched, including the DM notes on the-scratched-words and wenna that still say "not decided" about who wrote the words. If the second bell deserves its own thread page, create it and link it.

Who took the second bell, where it is and what it kept asleep are undecided: you may offer ideas marked as ideas, but do not decide. Do not change what happened or the heroes' stats. Report in two or three sentences what you changed and anything you could not settle.

- #42 `read_page` {"pages": ["guide:craft/helpers", "campaign", "wenna", "the-scratched-words", "the-brown-duck", "silent-mill/shrine", "silent-mill/hilde", "silent-mill/odo", "brannoc", "tilly", "silent-mill", "silent-mill/bell"]} (Check pages before closing session 2)
      # Helpers in the Background (craft)
      Page: guide:craft/helpers
      Summary: What to hand to background agents so that players wait less, what to tell them, and what must stay with you.
      
      If you can start background agents, use them for work the players would otherwise wait for. If you cannot, do the same
      work yourself when it holds up the game least.
      
      Three jobs are worth handing over:
      
      - **Saving what happened.** After a scene with a lot in it, speak first and let a helper save the events and
        new pages. One event takes one call, which is quicker to make yourself.
      - **Preparing what comes next.**  …

- #43 `write_page` {"title": "The Second Bell", "type": "thread", "summary": "A second, much bigger bell once hung just inside the old water gate under the mill. Someone cut the chain on the gate and took it away by boat.", "now": "Open. Brannoc and Tilly want to ask around the village and follow the boat down the river. Hilde has not been told about it.", "text": "What the players know:\n\n- The water gate is under the river bank, behind the willow near [[wenna]]'s hut, and leads to [[silent-mill/shrine]].\n- Its chain had been there for forty years. Wenna found it already cut on the night she went in, after [[silent-mill/bell]] was sold. The cut ends are still shiny.\n- A boat was pulled up there and left heavier than it came.\n- The empty iron hook just inside is like the one in the shrine, but as long as Tilly's arm.\n\n**For the DM: not decided** who took the bell, where it is, and what it kept asleep.\n\nIdeas only, none of them true yet:\n\n- Idea: [[vessa]] talked about the little silver bell on her way, and somebody who heard her came looking for more.\n- Idea: the big bell was not for the drowned of the flood but for something older in the river, which stirs further down as the boat goes by.\n- Idea: whoever has it sleeps as badly as Vessa did, and would be glad to be rid of it.\n- Idea: [[silent-mill/skrit]]'s sentries in the reeds saw or heard the boat at night."} (New open thread from session 2)
      Created the-second-bell.

- #44 `write_page` {"title": "Session 2", "type": "session", "summary": "Ended in Alder Ford with the riddle of the scratched words solved and a new one open: who took the second, much bigger bell.", "text": "**Where they are.** [[brannoc]] is in the village square with [[wenna]] and [[silent-mill/hilde]]. [[tilly]] and [[the-brown-duck]], now called Crisps, are at the water gate behind the willow. It is still the same day, and they are a short walk apart.\n\n**What they want.** To find [[the-second-bell]]. Nora wants to ask people in the village first. Tom wants to follow the boat, with Crisps as captain. Do both, in that order.\n\n**Unresolved**\n\n- Who cut the chain and took the second bell, where it is, and what it kept asleep. None of it is decided.\n- Tilly has not yet told Brannoc and Hilde about the big hook.\n- The village will light candles for Lise next week. Hilde promised it to Wenna.\n- From before: whether [[silent-mill/skrit]] gets winter food, and whether the village forgives [[silent-mill/odo]].\n\n**What happens next.** Begin with Tilly bringing the news to the square, then let the heroes ask around, and then put them on the river with Crisps in the bow. They have no boat yet. Ideas for the DM, not facts:\n\n- Idea: Wenna, Skrit's sentries or Odo each know one small thing about the boat, so that asking around pays off whoever they ask.\n- Idea: Wenna or Hilde lends them a boat.\n- Idea: come back in time for the candles, as a quiet ending.\n\n**For the table.** Nora (Brannoc) is a beginner and answers with kindness, so give her people to talk to. Tom (Tilly) loves the duck and wants to explore, and Crisps must be captain. This session was short and had no rolls, so a check or a small danger on the river would be a welcome change. When Action Surge, Tactical Mind or Cunning Action could help, say so in one sentence. No date is fixed for the next game.", "stats": {"session": 2}} (Session 2 write-up)
      Created session-2.

- #45 `write_page` {"page": "the-scratched-words", "summary": "Solved: Wenna scratched \"Do not sell what is not yours\" into the shrine under the mill, in anger after the bell was sold.", "now": "Closed. Brannoc, Tilly and Hilde know that [[wenna]] wrote them, and she is forgiven. What is still open is on [[the-second-bell]].", "text": "The words are under the carving behind the altar in [[silent-mill/shrine]], and they look fresh. [[wenna]] scratched them with her iron net spike on the night she came in by the old water gate, after [[silent-mill/odo]] had sold [[silent-mill/bell]]."} (Thread solved, outdated ideas removed)
      Changed the-scratched-words.

- #46 `write_page` {"page": "wenna", "text": "Tiny and very old. Her hut at the water's edge is hung all over with nets, and eleven candle stubs stand on the windowsill, as many as the flood drowned. Mends nets with an iron spike. Took to Crisps, [[the-brown-duck]], at once.\n\nHer sister Lise was nine and sang all day long. She is among the drowned.\n\n**Knows** the old water gate under the river bank, and that its chain was already cut when she went in. See [[the-second-bell]]. She wrote [[the-scratched-words]]."} (Replace undecided note with what is true)
      Changed wenna.

- #47 `write_page` {"page": "the-brown-duck", "text": "First seen on a nest in the reeds, under a little woven roof that someone had made to shelter it. It went along to the inn upriver and has stayed with [[tilly]] since.\n\nIts share of the reward is its own and is not counted in Tilly's gold.\n\n**For the DM:** Tom named it Crisps and wants it to be captain of the boat next time. Give it a small moment in each session, and do not put it in danger lightly."} (Duck has a name now)
      Changed the-brown-duck.

- #48 `write_page` {"page": "silent-mill/hilde", "text": "Leans on a boat hook. Counts things aloud when she is angry.\n\n**Wants** peace in the village, and nobody new to blame.\n\n**Knows** that the flood forty years ago drowned eleven people, that their bodies were never found, and that her\ngrandmother used to hear a bell from under the mill."} (Her old wants are fulfilled)
      Changed silent-mill/hilde.

- #49 `write_page` {"page": "silent-mill/odo", "now": "At the mill with Pip, has confessed and thanked the goblins. Told the truth when he swore that he did not scratch the words in the shrine."} (Writer of the words is known)
      Changed silent-mill/odo.

- #50 `write_page` {"page": "silent-mill/shrine", "now": "The silver bell hangs on its hook again, the wheel turns and the drowned sleep. The words by [[wenna]] are still there: [[the-scratched-words]]. The old water gate stands open, its chain cut.", "append": "**Since the heroes came:** the plank is gone, the wheel turns, and the bell is back on the hook over the altar. There is also a second way in, not drawn on this map: the old water gate under the river bank, behind the willow. A huge empty hook hangs just inside it. See [[the-second-bell]]."} (Water gate and second hook added)
      Changed silent-mill/shrine.

- #51 `write_page` {"page": "silent-mill", "append": "## Changed in play\n\nThe warning in the shrine was not carved last year: [[wenna]] scratched it after the bell was sold. The story goes on with [[the-second-bell]]."} (Story text contradicted what was played)
      Changed silent-mill.

- #52 `update_stats` {"page": "campaign", "set": {"end_of_session.changed_pages.answer": "Session 1: outdated summaries corrected, mill and shrine say how things are now, new pages for the brown duck and the scratched words. Session 2: pages of Wenna, Hilde, Odo, the duck, the shrine, the story and the scratched words corrected, new page for the second bell.", "end_of_session.heroes.answer": "Session 1: hit points, resources, conditions, traits and gold checked against the level 2 notes. All correct, nothing added. Session 2: checked again, unchanged, since there was no fight and nothing was spent or gained.", "end_of_session.level.answer": "Session 1: the drowned are at rest, both heroes are level 2, players told. Session 2: no level-up, both stay at level 2.", "end_of_session.next_time.answer": "Session 1: yes, on the page session-1. Who scratched the words is still undecided. Session 2: yes, on the page session-2. Wenna scratched the words; who took the second bell is undecided."}} (Session 2 checklist answers)
      The Silent Mill: end_of_session.changed_pages.answer: "Session 1: outdated summaries corrected, mill and shrine say how things are now, new pages for the brown duck and the scratched words." -> "Session 1: outdated summaries corrected, mill and shrine say how things are now, new pages for the brown duck and the scratched words. Session 2: pages of Wenna, Hilde, Odo, the duck, the shrine, the story and the scratched words corrected, new page for the second bell."; end_of_session.heroes.answer: "Session 1: hit points, resources, conditions, traits and gold checked against the level 2 notes. All  …

Reported: Task: close session 2 of ivory-trout-ladder in the notes.

I wrote `session-2` with the plan for next time, created the thread page `the-second-bell`, and added Session 2 answers to all four `end_of_session` entries. I also corrected outdated text on `the-scratched-words`, `wenna`, `the-brown-duck`, `silent-mill/hilde`, `silent-mill/odo`, `silent-mill/shrine` and `silent-mill`, where the story page's "carved last year" is still in the original text, with a note added below it that overrides it.

Still undecided, with ideas marked as ideas on `the-second-bell`: who took the second bell, where i

### Debrief of session 2

1. **Carried in my head:** mostly who knows what. Hilde didn't know about Wenna, Wenna knew about the chain, and only Tilly has seen the big hook. I also tracked where Crisps was, and rewrote her `now` in all five events. No numbers mattered, as we never rolled.

2. **Calls that went together:** `save_event` and `write_page`, when Hilde first named Wenna. `save_event` could create a page for someone new. Otherwise it was one `save_event` per story turn, which worked well.

3. **Misleading or too much:**
   - `open_game` sent the fight guide, full stats and attacks, and the whole finished story, none of which I used.
   - The bell's page still gave its trading price.
   - The story said the warning was carved last year, while the thread page said undecided.
   - Each save repeated the reminder to end with only the question.

4. **Decided without checking:**
   - I invented the water gate, its chain and the second hook without opening the shrine page or its map, to keep the players from waiting. They may not fit the map.
   - Wenna is "very old", but her sister was nine only forty years ago. That's a big age gap, and I didn't notice it or write it down.
   - I let Tilly find the clues at the gate without a roll, because the story needed them. I didn't record that choice.
   - I launched the helper without reading `guide:craft/helpers`, and only told the helper to read it.

5. **First changes:**
   - Add new pages to `save_event`.
   - Make `open_game` shorter when resuming: recap, heroes, open threads, and fight rules only when a fight starts.
   - Include a short list of the current place's exits and features, so improvised additions fit.

6. **Background agent:** one, at goodbye. It took about 39 seconds and 11 tool calls to write the session page, the checklist and the corrections, so the players could say good night without waiting. It caused no trouble that I saw, though I only have its report. It finished after they had left, so its finding that the heroes have no boat came too late to mention, and my last spoken message went to an empty room. No helper prepared the river trip, which would have been useful once they chose it.
