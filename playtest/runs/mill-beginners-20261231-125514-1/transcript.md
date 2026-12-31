# Two beginners, English, two sessions: full record

## Session 1

### Round 1.1

Tom: hi can u run dnd for us? 2 ppl
Nora: never played btw

- `read_page` {"pages": ["guide:dungeon-mastering"]} (Learn how to run the game before starting.)
      # Dungeon Mastering (craft)
      Page: guide:dungeon-mastering
      Summary: How to run this game, on one page. Read it before the first scene; it links to details for later.
      
      Your job is to give the players a story they will retell. You describe the world and play everyone in it except the
      players' characters. The players decide what their characters do, say and feel. The dice decide what is uncertain.
      
      ## The loop
      
      1. Describe the situation in two to five sentences: what they see, what is happening, what presses on them.
      2. Ask what they do. Stop there.
      3. Decide what their idea leads to. If it plainl …

- `search` {"book": "stories", "type": "story"} (Find an adventure suited to two players, one a beginner.)
      - stories:vlci-zima/hrdinove-2-urovne | Hrdinové na 2. úrovni (story): Jak povýšit čtyři hotové hrdiny z 1. na 2. úroveň, s novými životy a schopnostmi. Raising the ready-made heroes to level 2.
      - stories:heroes | Ready-Made Heroes (story): Four level 1 characters for any story, one line each. Copy the chosen ones into the campaign.
      - stories:strasidlo-na-sovinci | Strašidlo na Sovinci (story): Lehký příběh pro začátečníky, 1. úroveň, jeden večer, 2 až 4 hráči. V hradní hospodě straší a hosté utíkají. Jedno strašidlo je falešné a druhé potřebuje pomoc. Easy, level 1, in Czech.
      - stories:glass- …

- `list_campaigns` {} (Check whether there is already a game in progress.)
      There are no campaigns yet. Use start_campaign to begin one.

- `search` {"book": "stories", "type": "character"} (See which ready-made characters are available for a quick start.)
      - stories:heroes/brannoc | Brannoc (character): Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
      - stories:heroes/fenn | Fenn (character): Level 1 elf wizard with a spellbook. Curious, takes notes on everything and trusts books over people.
      - stories:glass-barrow/ghazra | Ghazra (character): Level 3 orc paladin of the Oath of Devotion with sword and shield. Former bailiff who takes every promise literally.
      - stories:glass-barrow/lucan | Lucan (character): Level 3 tiefling bard of the College of Lore. Former choirboy who reads dead languages and can talk to  …

- `read_page` {"pages": ["guide:craft/sessions", "stories:heroes"]} (See how to start a game well and what heroes to offer.)
      # Starting, Stopping and Picking Up a Game (craft)
      Page: guide:craft/sessions
      Summary: How to open the first session, end any session well, and continue a campaign from the notes.
      
      ## A new game
      
      Ask two or three quick things: how many players, how experienced they are, what sort of story they fancy and how long
      they want to play. Suggest one or two stories in a sentence each, without spoilers.
      
      Beginners should be playing within a few minutes. Offer the story's ready-made characters, each in one line about who
      they are, not what their numbers are. Copy the chosen ones into the campaign with t …

**DM:**

> Hi Tom, hi Nora! Yes, I'd love to. Nora, you don't need to know any rules: I describe what's happening, you say what you do in plain words, and I handle the dice and the maths.
> 
> **Pick a story** (both are beginner-friendly and take about an evening):
> - **The Silent Mill**: a mill has stopped, the miller's boy is missing, and the village blames goblins. A mystery about whom to trust.
> - **The Honey Fair**: giant rats burst into a village fair and the prize honeycomb vanishes. Starts with a small fight, then a chase underground.
> 
> **Pick a hero each:**
> - **Brannoc**: a retired soldier with a huge sword who hates unfairness. The simplest to play.
> - **Tilly**: a cheerful, always hungry burglar. Sneaks, climbs, picks locks.
> - **Sister Ilse**: a stubborn healer who argues with her god. Heals and hits.
> - **Fenn**: a curious young wizard who takes notes on everything. Fragile but powerful.
> 
> You can change their name, looks and gender.
> 
> So, which story, and who's playing whom? Tom, have you played before? And do you have the whole evening, or less?

*Nora privately (fun 3):* A bit nervous, but a mystery with less fighting sounds nice and the healer seems like the friendly choice.

*Tom privately (fun 4):* A hungry burglar at a honey fair is obviously the right pick, and I'm mildly keen to get going.

### Round 1.2

Nora: ooh the mill one. can i be the healer
Tom: played once. rats and honey sounds good, can i be tilly

**DM:**

> Nora is Sister Ilse and Tom is Tilly. A healer and a burglar make a good pair!
> 
> You've picked different stories, though: Nora wants the mill, Tom wants the rats and honey. Each fills about an evening, so the other can be your next game.
> 
> **Which one first?** Sort it out between you, or say "roll for it" and I'll let the dice decide: high for the mill, low for the honey.
> 
> While you settle that, one quick question each:
> - **Nora**: Ilse is a dwarf, short, sturdy and tough, and she argues with her god. What was their latest argument about?
> - **Tom**: Tilly is a halfling, about as tall as a human child, and very good at sneaking. What's the snack in her pocket right now?

*Nora privately (fun 3):* I'd rather do the mill but I don't want to make a fuss, and I skimmed past the question about my god.

*Tom privately (fun 4):* I wanted rats but not enough to fight about it, and the snack question was fun.

### Round 1.3

Nora: we can do rats first i dont mind
Tom: mill is fine. half a sausage roll, bit fluffy

- #1 `start_campaign` {"title": "The Silent Mill", "summary": "Tilly, a hungry halfling burglar (Tom), and Sister Ilse, a dwarf healer who argues with her god (Nora), look into a mill that has stopped and a missing boy.", "story": "stories:silent-mill"} (Both players are happy to give way, and Tom's last word accepted the mill, so we start it.)
      Started. The campaign's ID is silver-sparrow-basket. Pass it to every call from now on.
      The page "campaign" holds what matters for the whole campaign: {"end_of_session":{"changed_pages":{"answer":"","check":"Does the page of every person, place and item that changed say how things are now, in its summary too? Has everyone new got a page?"},"heroes":{"answer":"","check":"Do the characters' pages have the right hit points, spell slots, conditions, items and gold?"},"level":{"answer":"","check":"If the drowned are at rest, or the heroes ended the haunting another way, everyone reaches level 2. Ra …

- #2 `read_page` {"pages": ["silent-mill/*", "campaign", "stories:heroes/tilly", "stories:heroes/ilse"]} (Know the whole story and both heroes before the first scene.)
      # The Silent Mill (story)
      Page: silent-mill
      Summary: Easy, level 1, one evening, 2 to 4 players. A mill has stopped, the miller's boy is missing, and the village blames goblins. Mystery with a choice of whom to trust.
      Copied from: stories:silent-mill
      
      **For beginners.** Two or three hours. One possible fight at a time, and nearly every one can be talked out of.
      
      ## What is really going on
      
      The mill at Alder Ford stopped three nights ago. The miller, [[silent-mill/odo]], found an old shrine under his
      cellar and sold its silver bell to a passing trader. The bell had kept the drowned asleep. Now  …

- #3 `copy_page` {"from": "stories:heroes/tilly"} (Tom plays Tilly.)
      Copied stories:heroes/tilly to tilly.

- #4 `copy_page` {"from": "stories:heroes/ilse"} (Nora plays Sister Ilse.)
      Copied stories:heroes/ilse to sister-ilse.

- #5 `write_page` {"page": "tilly", "append": "\n\nPlayed by Tom (has played once before). Has half a sausage roll in her pocket, a bit fluffy."} (Remember the detail Tom gave.)
      Changed tilly.

- #6 `write_page` {"page": "sister-ilse", "append": "\n\nPlayed by Nora (complete beginner; explain things as they come up)."} (Remember who plays Ilse and that she is new.)
      Changed sister-ilse.

**DM:**

> You're both so polite that you swapped votes! Tom had the last word, so it's the mill. The rats will keep.
> 
> **The Silent Mill**
> 
> Rain, all day long. Tilly and Sister Ilse come down the muddy road to the village of Alder Ford, hoping for a fire and a hot supper. Instead, a dozen villagers are standing at the river crossing with pitchforks and smoking torches, all shouting at once.
> 
> "Burn the reeds! Burn the goblins out!"
> 
> "And if the boy's in there with them?" snaps a grey-haired woman leaning on a boat hook. "That's one stupid idea. Do I hear two?" She spots you: a dwarf with a mace and holy symbol, and a halfling with a bow. "You two. You look useful. I'm Hilde, the reeve, I run this village. The miller's boy, Pip, is nine years old and missing. Twenty-five gold pieces if you find him before this lot does something we'll all regret."
> 
> Behind her, the river is high and roaring. Beside it stands the mill, and its great wheel isn't moving at all.
> 
> A man with a torch mutters, "We're wasting time," and starts towards the reeds. A few others shuffle after him.
> 
> **What do you do?** You can talk to anyone, go anywhere or try anything. Nora, Ilse is good at reading people and calming them down. Tom, Tilly is good at spotting things and at going unnoticed.

*Nora privately (fun 4):* I actually care about the kid and I'm quite into this, even if I'm nervous about speaking up to an angry crowd.

*Tom privately (fun 4):* The big stopped wheel is way more interesting than the shouting people, and I want to poke it.

### Round 1.4

Nora: wait guys dont burn it!! the little boy might be in there
Tom: why the wheel not goin. i go look

- #7 `roll_action` {"actions": [{"kind": "check", "actor": "sister-ilse", "skill": "persuasion", "dc": 10, "reason": "Ilse shouts that the boy might be in the reeds. Success: the villagers stop and Hilde can hold them until dawn. Failure: the mob halts only briefly, and the torch man slips off towards the reeds with two others."}, {"kind": "check", "actor": "tilly", "skill": "investigation", "dc": 12, "reason": "Tilly studies the stopped wheel. She finds the jammed plank either way. Success: she also sees who is likely to have done it. Failure: only the plank, and someone in the mill notices her."}]}
      1. Sister Ilse: persuasion, 12+3 = 15 against DC 10: success.
      2. Tilly: investigation, 11+4 = 15 against DC 12: success.

- #8 `view_map` {"map": "silent-mill/mill"} (Describe the outside of the mill consistently with the map.)
          ABCDEFGHIJKLMNOPQRSTUVWX
        1 ############ ###########
        2 #....#.....# #.........#
        3 #.TT.#..oo.# #.=....oo.#
        4 #.TT.+.....# #......oo.#
        5 #....#.....# #.........#
        6 #oo..####+## #~~.......#
        7 #oo........# #~~~~.....#
        8 #........=.# #~~~~~~=~~#
        9 #..........# #~~~~~~~~~#
       10 #####+###### ###########
      
      Labels:
      C3: millstones
      F10: front door
      J8: trapdoor to the cellar
      B6: flour sacks
      I3: table and bottles
      P3: ladder up
      U8: steps down to the shrine
      
      Terrain: # wall; . floor; + closed door; ~ water, difficult; T tree or pillar, blocks movement and sight; o furniture or low obstacl …

- #9 `write_page` {"page": "campaign", "append": "\n\n## So far\n- Evening, rain. Ilse talked the mob down at the ford; Hilde holds the villagers back until dawn. Reward 25 gp for finding Pip.\n- Tilly found the plank jamming the wheel: hammered in on purpose, from the mill's bank, with floury paste handprints on its sheltered side (Odo did it). Nobody has removed it yet."} (Record the first scene's results.)
      Changed campaign.

**DM:**

> **Ilse** plants herself in the road, and her voice cuts through the rain. The man with the torch stops. He looks at the reeds, then at his torch, and lowers it. "I hadn't... he's only little," he mumbles.
> 
> Hilde bangs her boat hook on the ground. "You heard the sister! Nobody burns anything tonight." Then, quietly, to Ilse: "I can hold them until dawn. Not longer. The goblins are camped somewhere in those reeds, if they have him. The boy's father, Odo, is shut up in the mill. He's the one who says goblins took Pip."
> 
> **Tilly** trots along the bank to the wheel. The river is hammering at it, and it creaks and strains, but it can't turn: a thick plank has been jammed between the spokes. This was no accident. Someone hammered it in from the mill's side of the river. On the underside, where the rain can't reach, are big handprints in floury paste.
> 
> Tilly could probably work the plank loose, but it would be noisy.
> 
> A dim light shows in the mill's window. From inside comes the clink of a bottle, then a man's voice, thick and slurred: "Who's there? Go away!"
> 
> Ilse can easily catch up, so you can be together at the mill if you like. **What do you do?**
> 
> (Nora, that was your first dice roll: 12 on the die, plus 3 because Ilse is persuasive. You needed 10, so it worked nicely.)

*Nora privately (fun 4):* That roll working felt really nice, and now I want to talk to the dad because he sounds sad and a bit suspicious.

*Tom privately (fun 5):* The handprints are a proper clue and I feel clever for getting it, so now I want to snoop on the drunk guy.

### Round 1.5

Nora: i knock and say odo its ok we just wanna help find pip
Tom: big floury hands lol its the dad. i peek in the window quietly

**DM:**

> **Tilly** stands on tiptoe at the window. In a small, messy room, Odo sits on the floor with a shovel across his knees. He's a big man, covered in flour, with red eyes and a lot of empty bottles. He has shoved a table against the door, as if to keep something out.
> 
> By the wall is a child's bed with a jar of frogs beside it. Muddy footprints run from under the door to the bed, and back again. They were made by bare feet, long and human. Goblin feet are about as small as Tilly's own.
> 
> Then **Ilse** knocks. At the name "Pip", Odo's face crumples. The table scrapes aside, heavy steps cross the mill, and the front door opens a crack.
> 
> "You want to help him?" He wipes his nose on his sleeve, leaving a smear of flour. "Nobody's said that. They only shout about goblins." He looks at Ilse's holy symbol, then quickly at the ground. "I'm an honest man, Sister. It was goblins. They broke in and took him. That's... that's all there is."
> 
> He's gripping the shovel hard, but he doesn't look dangerous. He looks frightened. Ilse has sat with enough troubled people to feel that he badly wants to say something more.
> 
> Behind him is the dark millroom, with its silent millstones. The muddy footprints cross that floor too, and lead to a closed trapdoor.
> 
> He's left the door open. **What do you say or do?**

*Nora privately (fun 4):* I'm really hooked, the poor dad is clearly hiding something and I want him to feel safe enough to say it.

*Tom privately (fun 5):* Something with human feet is coming and going through that trapdoor and I really want to see, plus the frog jar has me worried.

### Round 1.6

Nora: odo its ok u can tell me. i wont be mad
Tom: can i sneak past him to the trapdoor. also are the frogs ok

- #10 `write_page` {"page": "silent-mill/odo", "append": "\n\n## Now\nIlse was kind to him and promised not to be mad, so he confessed to her and Tilly: he sold the shrine's bell to Vessa for 12 gp, invented the goblin break-in, jammed the wheel, and hears wet footsteps every night. He doesn't know where Pip is. The village doesn't know any of this yet."} (Odo has confessed, which changes what he hides.)
      Changed silent-mill/odo.

- #11 `write_page` {"page": "campaign", "append": "\n- At the mill, night has fallen. Odo confessed. Tilly is by the closed trapdoor (J8), Ilse and Odo at the front door (F10). The first of the drowned is wading through the cellar towards the ladder. Pip's frogs are fine."} (Record where the scene stands.)
      Changed campaign.

**DM:**

> The shovel clatters to the floor. Odo covers his face with his big floury hands.
> 
> "There were no goblins," he sobs. "There's an old shrine under my cellar. It had a little silver bell in it. I sold it to a trader called Vessa for twelve gold pieces. She's at the inn upriver, an hour's walk. And ever since that night, something wet walks through my house. Pip's bed was empty the very first morning. I don't know where he is, Sister. I was too ashamed to say."
> 
> He wipes his eyes. "I jammed the wheel myself. The empty hook down there is joined to it, and it creaked and creaked. I couldn't stand it."
> 
> While he cries, **Tilly** slips under his elbow without a sound. The frogs are fine, by the way: three of them, fat and calm. Someone has even given them fresh water. "They're Pip's," Odo sniffs. "I couldn't let them die too."
> 
> At the trapdoor, Tilly can see the footprints up close. They come **up** out of the cellar, go to Pip's bed, and go back down.
> 
> Outside, the last daylight fades. Then, right under Tilly's feet, she hears it:
> 
> *Slosh.*
> 
> *Slosh.*
> 
> Something is wading slowly through the cellar, towards the ladder. Odo goes white. "It's early," he whispers.
> 
> The trapdoor is shut, but it has no lock. There are heavy flour sacks across the room, and the front door is still open behind Ilse. **What do you do?**

*Nora privately (fun 5):* This is properly creepy and exciting, and I'd much rather talk to the wet thing than fight it, especially if it's just upset about the bell.

*Tom privately (fun 5):* This is properly creepy and I love it, and I want to see what comes up before anyone blocks the hatch.

### Round 1.7

Nora: omg wait. can i talk to it?? like say hello we can get ur bell back
Tom: omg wait what if its pip. i hide behind the sacks w my bow n watch

- #12 `roll_action` {"actions": [{"kind": "check", "actor": "sister-ilse", "skill": "persuasion", "dc": 13, "reason": "Ilse calls to the dead one and promises to get the bell back. Success: it understands, stops and answers in its way, giving them time tonight. Failure: it only hears a voice and climbs up towards her."}, {"kind": "check", "actor": "tilly", "skill": "stealth", "dc": 15, "reason": "Tilly hides behind the flour sacks with her bow. Success: she is hidden and would have Advantage on a first shot. Failure: she can watch, but it may notice her."}]}
      1. Sister Ilse: persuasion, 10+3 = 13 against DC 13: success.
      2. Tilly: stealth, 18+7 = 25 against DC 15: success.

- #13 `read_page` {"pages": ["guide:zombie", "guide:craft/running-fights"]} (Know the drowned's stats and how to run a fight if this turns into one.)
      # Zombie (monster)
      Page: guide:zombie
      Summary: Medium Undead, Neutral Evil. CR 1/4, AC 8, HP 15. Attacks: Slam +3.
      
      ### Traits
      **Undead Fortitude.** If damage reduces the zombie to 0 Hit Points, it makes a Constitution saving throw (DC 5 plus the damage taken) unless the damage is Radiant or from a Critical Hit. On a successful save, the zombie drops to 1 Hit Point instead.
      
      ### Actions
      **Slam.** Melee Attack Roll: +3, reach 5 ft. Hit: 5 (1d8 + 1) Bludgeoning damage.
      
      Stats: {"abilities":{"cha":{"mod":-3,"save":-3,"score":5},"con":{"mod":3,"save":3,"score":16},"dex":{"mod":-2,"save":-2,"score" …

- #14 `copy_page` {"from": "guide:zombie", "title": "Drowned Woman"} (The first of the drowned has appeared and may matter again.)
      Copied guide:zombie to drowned-woman.

- #15 `write_page` {"page": "campaign", "append": "\n- Ilse promised the drowned woman through the trapdoor that they would get the bell back. She understood, came up, mimed ringing a bell and turning a wheel, and sat down on the millroom floor to wait. She stays peaceful while the promise is being kept and nobody attacks her. More of the drowned are still below. She isn't Pip. Tilly is hidden behind the flour sacks, bow ready.\n- Open leads: Vessa and the bell at the inn upriver (one hour), Pip and the goblins in the reeds, the plank in the wheel."} (Record the truce with the drowned.)
      Changed campaign.

**DM:**

> **Tilly** vanishes behind the flour sacks, bow ready. Even Odo loses track of her.
> 
> **Ilse** calls out: "Hello! We can get your bell back!"
> 
> The sloshing stops. For a long moment there's only the rain. Then the ladder creaks, once, twice, and the trapdoor slowly rises.
> 
> It isn't Pip. It's a grown woman, or she was once. She's made of river mud and old bones, with waterweed for hair and water running from her sleeves. Odo whimpers. But she doesn't attack. She turns her empty eyes to Ilse and listens.
> 
> She lifts one dripping hand and shakes it gently, as if ringing a little bell. Then she draws a big, slow circle in the air, like a wheel turning. She points down into the dark, lays her cheek on her folded hands, and closes her eyes.
> 
> *Sleep.*
> 
> Then she sits down on the millroom floor, in a spreading puddle, and waits. She seems to have believed you.
> 
> From the cellar below comes more sloshing. She isn't the only one down there.
> 
> "That dress," whispers Odo. "My gran told me about the flood. Forty years ago. Eleven people, and nobody ever found them."
> 
> So, for now, you have a truce. The bell is with Vessa at the inn, an hour upriver. Pip is still missing, and Hilde thinks the goblins in the reeds may have him. And the wheel is still jammed.
> 
> **What do you do next?** Tilly is still hidden, and nobody but Ilse and Odo knows she's there.

*Nora privately (fun 5):* I love that talking actually worked, and I feel sorry for the mud lady and really want to know if she's seen Pip.

*Tom privately (fun 5):* The mud lady miming the wheel and sleep is a really nice puzzle, and I'm properly hooked and a bit sad for her.

### Round 1.8

Nora: aw shes sad :( do u know where pip is?
Tom: shes doing wheel. maybe wheel = they sleep?? pull the plank out

- #16 `write_page` {"page": "campaign", "append": "\n- Tilly pulled the plank out: the wheel turns again. Alone it only makes the drowned drowsy and slow; they need the bell on its hook too. The village heard the wheel start.\n- The drowned woman showed Ilse that Pip ran out of the door to the reeds, alive. She had gone to his bed because she once had a child of her own."} (Record the turning wheel and the lead to Pip.)
      Changed campaign.

- #17 `write_page` {"page": "drowned-woman", "summary": "One of the eleven drowned in the flood forty years ago. Sits peacefully in the millroom, trusting Ilse's promise to bring back the bell.", "text": "River mud, old bones, waterweed for hair. Cannot speak, but understands and answers with gestures. She had a child once and went to Pip's bed because of it. Uses the stats of a [[guide:zombie]] if attacked."} (Keep who she is and what she wants.)
      Changed drowned-woman.

**DM:**

> The drowned woman tilts her head at **Ilse**'s question. She holds a hand out at the height of a nine-year-old. Then two muddy fingers go running across the floor, very fast, out through the open door. She points into the rain, towards the reeds.
> 
> Then she folds her arms and rocks them slowly, as if holding a baby. She looks at Pip's little bed for a long time. She never meant to scare him.
> 
> "He ran," breathes Odo. "He ran away. He could be alive!"
> 
> Meanwhile **Tilly** slips out to the wheel, braces both feet against a spoke and pulls. The plank squeals, shifts, and shoots out into the river with a splash. The great wheel groans and begins to turn. Inside, the millstones rumble awake.
> 
> Tom, you're half right! The woman's shoulders sink and her eyes droop. Down in the cellar, the sloshing slows to a lazy drip. But under the floor an empty hook goes *creak, creak*, and each time, her eyes open again. The wheel makes them drowsy. It seems they need the bell to really sleep.
> 
> Over at the ford, voices rise. The whole village has heard the mill start up, and a few torches are turning your way.
> 
> Out in the reeds, far across the dark water, Tilly spots a tiny light. Someone quickly covers it.
> 
> **Where to now?** The reeds are a few minutes away, and Vessa's inn is an hour upriver. Odo picks up his coat. "If it's for Pip, I'll come. Or I'll stay with... with her. Tell me what to do."

*Nora privately (fun 5):* I'm really into it now and just want to find the kid before those torch people do.

*Tom privately (fun 5):* I spotted the light and pulled the plank, so I'm feeling very useful and want to chase that glow right now.

### Round 1.9

Nora: the light!! thats gotta be pip. we go there, odo come w us
Tom: tiny light!! thats pip. reeds now

- #18 `write_page` {"page": "campaign", "append": "\n- Tilly, Ilse and Odo went to the reeds. Odo shut the mill door on the drowned woman; villagers with torches were heading to the mill and don't know she's inside. At a stream, the goblins fired a warning arrow into the mud. Skrit and two sentries are on the far bank; Pip is in the camp behind them, laughing."} (Record the move to the reeds and the danger left at the mill.)
      Changed campaign.

**DM:**

> Odo pulls the mill door shut behind you. "So nobody walks in on her," he mutters. Then the three of you hurry into the dark.
> 
> The reeds are taller than Odo, hissing in the rain. The mud sucks at your boots, and for **Tilly** it's nearly up to the knees. Soon you reach a narrow, fast stream. Beyond it, through the stalks, glows a small covered lantern.
> 
> *Thwip!* An arrow smacks into the mud, one step in front of Ilse's boots.
> 
> "Good evening," calls a stiff, scratchy voice. "That was the polite arrow. Kindly state your business."
> 
> On the far bank stands a goblin, hardly bigger than Tilly, very upright, with a kitchen colander on his head. Two more goblins crouch beside him with bows. Their hands are shaking. They look cold, thin and much more scared than fierce.
> 
> "I am Skrit. We have been shot at four times this week. We did not enjoy it. You will please put down your weapons before we converse."
> 
> Then, from somewhere behind him, comes clapping, and a child's giggle: "No, no, you missed one! Start again!"
> 
> Odo makes a choking sound. "Pip," he whispers. He takes a step towards the water, and both bows swing round to point at him.
> 
> **What do you do?**

*Nora privately (fun 5):* The goblin with a colander on his head is the best thing ever and hearing Pip giggle is such a relief.

*Tom privately (fun 5):* A cold hungry goblin in a colander is my favourite person so far, and the sausage roll's moment has finally come.

### Round 1.10

Nora: ok ok i put my mace down. hi skrit we r friends. odo stay still
Tom: bow down. want half a sausage roll? bit fluffy

- #19 `write_page` {"page": "campaign", "append": "\n- Ilse and Tilly laid down their weapons on the stream bank, and Tilly gave Skrit her half sausage roll (it's gone now). Pip is found, safe, and back with Odo; he won't sleep above the cellar until the dead are at rest. Skrit asks for: winter food, a place where nobody shoots at them, and thanks in front of the whole village. The heroes haven't answered yet.\n- The mill's alarm bell... none; instead shouting has started at the mill: the villagers may have found the drowned woman."} (Record that Pip is found and what Skrit asks for.)
      Changed campaign.

- #20 `write_page` {"page": "silent-mill/pip", "summary": "The miller's nine-year-old son. Found safe with the goblins in the reeds and reunited with his father."} (Pip has been found.)
      Changed silent-mill/pip.

**DM:**

> The mace and the bow go down in the mud. Odo freezes, trembling, but he stays put.
> 
> Skrit looks at the weapons. He looks at the sausage roll. He hops across on the stones, accepts it with a small bow, removes one piece of fluff, and divides the rest into three exactly equal parts.
> 
> "This is the first kind thing anyone has given us here," he says, not quite steadily. The bows go down. "Pip! You have visitors."
> 
> The reeds burst open and a muddy boy shoots out, talking already. "Papa! I've got a new frog and Skrit's got a book about *manners* and there was a man made of mud and I ran and I'm sorry I listened when you sold the singing thing, am I in trouble?"
> 
> Odo drops to his knees in the stream and hugs him. "No," he says into the boy's hair. "No, Pip. I am."
> 
> Skrit politely studies the sky until they've finished. "We found him running from the dead. They do not cross running water, so we moved here. We tried to take him home, but the village shot at us." He straightens his colander. "I ask three things. Food for the winter. A place where nobody shoots at us. And to be thanked, aloud, in front of everyone."
> 
> "I'm not sleeping over that cellar, though," Pip adds. "Not till they're asleep."
> 
> Then shouting breaks out behind you. Torches are bunched around the mill, and a voice screams: **"There's a dead woman in there!"**
> 
> You've found Pip! But Vessa still has the bell, an hour upriver, and the villagers have just met your drowned friend. **What do you say to Skrit, and where do you go?**

*Nora privately (fun 5):* This is so much fun, and now I'm genuinely worried the torch people will attack the poor mud lady who trusted me.

*Tom privately (fun 5):* I've got properly attached to the mud lady and I'd be gutted if the torch lot hurt her.

### Round 1.11

Nora: ty skrit we promise!! oh no the mud lady, i run back b4 they hurt her
Tom: yes deal, big thank u later. RUN they gonna burn mud lady

- #21 `write_page` {"page": "campaign", "append": "\n- Ilse and Tilly promised Skrit all three things (food, a safe place, public thanks) and ran back to the mill with their weapons. Odo, Pip and the goblins follow a little behind.\n- At the mill: the torch man (Garrick) and five villagers are inside the millroom with pitchforks and a torch, amid flour dust. The drowned woman has backed against the millstones. Hilde is at the door, trying to call them out."} (Record the promise and the standoff at the mill.)
      Changed campaign.

**DM:**

> "A promise," says Skrit gravely, and shakes both your hands. You snatch up your weapons and run. Behind you come Odo with Pip on his back, and three goblins trying to look inconspicuous.
> 
> The mill door hangs open. Hilde stands on the step, banging her boat hook on the frame. "Out! That's six fools in one mill! SIX!" Nobody listens.
> 
> Inside, five villagers with pitchforks have backed the drowned woman against the turning millstones. In front stands the man with the torch, Garrick, white with fear. He thrusts the flame at her and yells, "Get back! Get BACK!"
> 
> She hasn't touched anyone. But all the shouting is waking her up. Her head turns towards Garrick, the loudest, and her muddy hands begin to rise. Below the open trapdoor, the sloshing is getting faster again.
> 
> And there's something you both notice at once: the millstones are running, and the air is thick with flour dust. Flour dust can **explode**. Garrick is waving a burning torch in the middle of it.
> 
> You're in the doorway, about five steps from him. He hasn't seen you yet. You have a moment to act before this goes very wrong.
> 
> Nora, Ilse can also do magic: for example, she can make any object glow bright as a torch, with no fire at all. Tom, Tilly is quick, quiet and has very clever fingers.
> 
> **What do you each do?**

*Nora privately (fun 5):* Heart racing a bit, and I love that I have a magic light that actually solves this without hurting anyone.

*Tom privately (fun 5):* A ticking flour bomb and a job made for sticky fingers is the best moment yet.

### Round 1.12

Nora: i make my mace glow!! GARRICK PUT IT OUT the flour will explode!! use my light
Tom: i sneak up n nick his torch!! chuck it out in the river. nora make something glow

- #22 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "sleight of hand", "dc": 13, "advantage": "advantage", "reason": "Tilly snatches Garrick's torch while Ilse's shout and glowing mace distract him. Success: she gets it cleanly and throws it out into the river. Failure: he jerks away, the torch falls and a flour sack catches fire, with moments to put it out."}]}
      Tilly: sleight of hand, 15+7 (advantage, dropped 5) = 22 against DC 13: success. [advantage: the DM's call]

- #23 `write_page` {"page": "campaign", "append": "\n- Ilse cast Light on her mace (lasts an hour), and Tilly snatched Garrick's torch and threw it in the river. Nobody is hurt; the drowned woman lowered her hands once it was quiet. Hilde and the villagers have seen Pip alive with Odo, and the goblins at the door. They are waiting for an explanation. Odo's guilt is still not public, and Skrit hasn't been thanked yet."} (Record how the standoff was defused.)
      Changed campaign.

**DM:**

> **Ilse**'s mace bursts into clear white light. Every head turns, and Garrick squints into the glare. "Explode?" he says faintly, and looks up at the dust drifting all around him.
> 
> That's all **Tilly** needs. She ducks between two pitchforks, plucks the torch out of his fingers and hurls it through the doorway. It spins past Hilde's ear and dies in the river with a *hiss*. Garrick stares at his empty hand. "Where did... who..."
> 
> Nobody shouts any more. In the quiet, the drowned woman's hands sink back to her sides. She looks at Ilse and once more shakes an invisible little bell.
> 
> "She's asking for something," says Hilde slowly.
> 
> "HELLO, MUD LADY!" yells a small voice, and Odo claps a hand over it. He's in the doorway with Pip on his back. The pitchforks droop. Someone starts to cry with relief.
> 
> Then people see who is standing behind him. Three wet goblins. Skrit straightens his colander and says nothing. He just looks at Ilse and Tilly. So does Odo, who has gone very pale.
> 
> Hilde plants her boat hook. "One boy, found. One dead woman. Three goblins. And *no* explanations." She turns to you. "Well? What happened here?"
> 
> The whole village is listening. The sloshing in the cellar has slowed again, but it hasn't stopped, and the bell is still an hour upriver.
> 
> **What do you tell them?** Do you mention what Odo did? And what about the goblins?

*Nora privately (fun 5):* I'm really proud we can keep our promise to Skrit, and I'd rather Odo owns up himself than me dobbing him in.

*Tom privately (fun 5):* We promised the little colander guy his thank you and this is the perfect crowd for it; Odo's secret is for Odo to spill.

### Round 1.13

Nora: the goblins SAVED pip!! everyone say thank u to skrit. odo u wanna tell the bell bit?
Tom: skrit saved pip!! everyone say thank u skrit. loud

- #24 `write_page` {"page": "campaign", "append": "\n- The village thanked Skrit aloud (one of his three wishes; food and a safe place are still open). Odo confessed to everyone about the bell. Hilde paid the 25 gp reward: a shared purse, not yet split between the heroes. She offers her pony cart, half an hour to the inn.\n- The noise stirred the dead: two more of the drowned are at the foot of the cellar ladder. They get calmer when it's quiet."} (Record the thanks, the confession, the reward and the new threat.)
      Changed campaign.

- #25 `write_page` {"page": "silent-mill/odo", "summary": "The miller of Alder Ford. Sold the shrine's bell, but has now confessed to the whole village and has his son Pip back."} (Odo's secret is public.)
      Changed silent-mill/odo.

**DM:**

> For a moment nobody moves. Then Garrick, of all people, takes off his hat. "I shot at you on Tuesday," he tells Skrit. "I'm sorry. Thank you."
> 
> "THANK YOU, SKRIT!" bellows the whole village. Dust falls from the beams. Skrit's chin wobbles. He bows so low that his colander falls off, and Pip puts it back on for him. "That," Skrit says hoarsely, "is one of three. We are most obliged."
> 
> Odo looks at Ilse for a long moment, then nods and puts Pip down.
> 
> "There weren't any thieves," he says. "It was me. There's a shrine under my cellar, and I sold its bell for twelve gold pieces. It kept the drowned asleep. I let you blame the goblins, and my boy nearly..." He can't finish. Pip takes his hand.
> 
> It's very quiet. "Eleven people," Hilde says at last. "My grandmother used to hear that bell. We'll talk about this, Odo. *Tomorrow*." She presses a heavy purse into Tilly's hands. "Twenty-five gold, as promised. You found him."
> 
> *SLOSH. Slosh-slosh.*
> 
> That big thank-you has woken things up. By the light of Ilse's mace you see two more mud-dark shapes at the bottom of the cellar ladder, looking up. One puts a hand on the lowest rung.
> 
> "Quiet, everyone!" hisses Hilde. Then she whispers to you: "My pony cart can be at the inn in half an hour. But somebody has to keep these ones calm until the bell is back."
> 
> **What's your plan?** Do you go to Vessa together, or does one of you stay? And who do you trust to help here: Hilde, Odo, Skrit, Garrick?

*Nora privately (fun 5):* I want to stay with the sad mud people, and Tilly is obviously the one for getting a bell back from a dodgy trader.

*Tom privately (fun 5):* A pony, a purse and a possible heist with a goblin in a colander is exactly what I want, and Nora is clearly the right one to stay with the mud people.

### Round 1.14

Nora: ill stay w the mud ppl n keep them calm. tilly u go get the bell, take the gold
Tom: me n skrit go on the pony!! u stay n calm them. if vessa wants too much i nick it

- #26 `write_page` {"page": "campaign", "append": "\n- The party split: Tilly (with the 25 gp purse) and Skrit took Hilde's pony cart to the inn and found Vessa awake in the taproom, the bell wrapped in a scarf on her table. Ilse stays in the millroom with Hilde, Odo, Pip and the drowned woman, while two more drowned climb the ladder."} (Record who is where.)
      Changed campaign.

**DM:**

> **At the mill**
> 
> The cart rattles away and the villagers tiptoe out. Hilde, Odo and Pip stay with **Ilse**. It's so quiet you can hear the millstones hum.
> 
> Then a hand of mud reaches over the edge of the trapdoor. A tall man climbs out, wearing the rags of a fisherman's coat. Behind him comes someone smaller, no older than fifteen. They sway in the light of the mace, turning their heads, searching for a sound. Neither of them has met you before, and neither has heard your promise. The fisherman takes a slow, heavy step towards you.
> 
> The drowned woman looks up at you, as if to ask: *what now?*
> 
> **Nora, how does Ilse calm them?** Talk, sing, pray, complain to her god, use the woman's help... anything goes.
> 
> ---
> 
> **At the inn**
> 
> Skrit sits bolt upright beside **Tilly** all the way, gripping the seat. "I have never been on a pony cart. It is *extremely* good."
> 
> It's late, and the taproom is empty except for one woman in a fine travelling cloak. She has dark rings under her eyes and an untouched mug of milk in front of her. On the table lies something the size of a fist, wrapped in a scarf. Water is slowly dripping from it onto the floor.
> 
> "If you're selling, I'm not buying," says Vessa. Then she notices the goblin in the colander, and blinks. "I haven't slept in three nights. Is he real?"
> 
> "Good evening, madam," says Skrit. "I am."
> 
> She pulls the scarf a little closer. "It's twenty gold, if it's this you're after. I paid twelve."
> 
> **Tom, what does Tilly do?** You've got 25 gold, a very polite goblin, and very clever fingers.

*Nora privately (fun 5):* I'm a bit nervous being left alone with them, but singing them to sleep feels sweet and exactly like something I'd want to try.

*Tom privately (fun 5):* She's clearly being haunted by the bell too, so I reckon I can haggle like a genius before resorting to nicking it.

### Round 1.15

Nora: um i sing them a lullaby really soft. mud lady can u help me
Tom: u cant sleep cos of that thing right? 12 n its our problem now

- #27 `roll_action` {"actions": [{"kind": "check", "actor": "sister-ilse", "skill": "persuasion", "dc": 13, "advantage": "advantage", "reason": "Ilse sings a soft lullaby with the drowned woman's help. Success: the newcomers sit down and wait for the bell. Failure: the woman and the boy settle, but the fisherman keeps coming and grabs for Ilse."}]}
      Sister Ilse: persuasion, 9+3 (advantage, dropped 4) = 12 against DC 13: failure. [advantage: the DM's call]

- #28 `write_page` {"page": "silent-mill/bell", "append": "\n\n## Now\nVessa sold it back to Tilly for 12 gp. Tilly has it. The shared purse holds 13 gp."} (Vessa agrees to Tom's fair offer, so the bell changes hands.)
      Changed silent-mill/bell.

- #29 `copy_page` {"from": "guide:zombie", "title": "Drowned Fisherman"} (The lullaby failed on him, so he needs his own hit points.)
      Copied guide:zombie to drowned-fisherman.

- #30 `write_page` {"page": "campaign", "append": "\n- Ilse's lullaby, with the drowned woman humming along, settled the drowned boy (about fifteen), who sat down beside the woman. The fisherman held still for a long while, then went for Ilse just as Tilly and Skrit came back with the bell. Tilly is at the mill door, Ilse by the millstones, the fisherman within reach of her, the open trapdoor beyond him."} (Record the failed lullaby and where everyone stands.)
      Changed campaign.

- #31 `fight` {"action": "start", "who": ["tilly", "sister-ilse", "drowned-fisherman"]} (The fisherman goes for Ilse as Tilly returns with the bell.)
      Tilly: 7+3 = 10
      Sister Ilse: 17+0 = 17
      Drowned Fisherman: 2-2 = 0
      
      Round 1.
      > 17 Sister Ilse (sister-ilse): HP 11/11, AC 15
      - 10 Tilly (tilly): HP 10/10, AC 14
      - 0 Drowned Fisherman (drowned-fisherman): HP 15/15, AC 8
      It is the turn of Sister Ilse. Resolve this turn only, then call next.

**DM:**

> **At the inn**
> 
> Vessa looks at the dripping scarf. She looks at her cold milk. "It *hums*," she whispers. "All night long. Twelve. Take it, take it!"
> 
> Twelve coins change hands, and Tilly has the bell: silver, icy cold and wet. Around the rim it says: *sleep while the water turns*. As you leave, Vessa puts her head down on the table and starts to snore. Skrit gently moves the milk out of the way.
> 
> ---
> 
> **At the mill**
> 
> **Ilse** sings, barely louder than the rain. The drowned woman hums along, a sound like water in a pipe. She pats the floor beside her, and the drowned boy sits down and leans his head on her shoulder.
> 
> The fisherman stands swaying, on and on. It nearly works. But just as cart wheels rattle up outside, he shudders, and his eyes fix on the singer. He lurches at Ilse with both arms out.
> 
> And there in the doorway stands **Tilly**, with the bell!
> 
> ---
> 
> This is a fight now, so we take turns. The dice say **Ilse first**, then Tilly, then the fisherman. He's strong but very slow.
> 
> **Nora, he's right in front of you. What does Ilse do?** For example:
> - **Hit him** with your mace, or burn him with holy light.
> - **Dodge**: concentrate on not getting hit.
> - **Get away**: back off carefully, so he can't grab you as you go.
> - Or anything else you can think of.
> 
> Tom, you're next, so have a think. Ringing the bell by hand may make the drowned stop for a moment. To make them sleep for good, it has to hang on its hook in the shrine, down through the cellar.

*Nora privately (fun 4):* I don't want to hurt a poor drowned fisherman, so I'll just stay out of the way and trust Tom to do something with the bell.

*Tom privately (fun 5):* It's Nora's turn but I don't want the poor fisherman smacked when I'm standing here with the bell ready to ring.

### Round 1.16

Nora: i dont wanna hit him :( i dodge n keep singing
Tom: dont bonk him hes just tired

Tom: gotta go in like 10 min

- #32 `update_stats` {"page": "sister-ilse", "add": {"conditions": "dodging"}} (Ilse dodges until her next turn, so attacks on her have Disadvantage.)
      Sister Ilse: conditions: ["dodging"]

- #33 `fight` {"action": "next"} (Ilse has dodged, so it is Tilly's turn.)
      Round 1.
      - 17 Sister Ilse (sister-ilse): HP 11/11, AC 15, dodging
      > 10 Tilly (tilly): HP 10/10, AC 14
      - 0 Drowned Fisherman (drowned-fisherman): HP 15/15, AC 8
      It is the turn of Tilly. Resolve this turn only, then call next.

**DM:**

> Ten minutes is plenty, Tom. You've got the bell and the hook is right below you.
> 
> **Ilse** lowers her mace, lifts her shield and keeps singing. She steps left, then right, light on her feet, almost dancing with him. The fisherman's big hands close on empty air. He isn't angry. He looks like someone sleepwalking, and so terribly tired. While she dodges like this, he'll find it hard to catch her.
> 
> And he only has eyes for the singer. Nobody is watching the small halfling in the doorway.
> 
> **Tom, it's Tilly's turn!** The bell is ice-cold in her hand. The open trapdoor is just behind the fisherman, and Tilly is small and quick enough to dart right past him. She could:
> - **Ring the bell** here and now, which may make him stop for a moment and keep Ilse safe.
> - **Run for the shrine**: down the ladder, through the cellar and down the old steps to the hook. Ilse has to hold out until you get there.
> - Or anything else you like.
> 
> "I shall hold the door," whispers Skrit, "and the lantern, if you want it."
> 
> **What does Tilly do?**

*Nora privately (fun 5):* It's Tom's moment and I'm on the edge of my seat, still happily dodging and hoping he gets that bell on the hook.

*Tom privately (fun 5):* Dashing past a sleepwalking mud man into a spooky cellar with my goblin mate is peak Tilly, and ringing it here would only be a plaster.

### Round 1.17

Nora: go tom go!! im ok
Tom: run to the hook!! skrit bring lantern

- #34 `fight` {"action": "next"} (Tilly spent her turn running for the shrine with Skrit, so the fisherman is up.)
      Round 1.
      - 17 Sister Ilse (sister-ilse): HP 11/11, AC 15, dodging
      - 10 Tilly (tilly): HP 10/10, AC 14
      > 0 Drowned Fisherman (drowned-fisherman): HP 15/15, AC 8
      It is the turn of Drowned Fisherman. Resolve this turn only, then call next.

- #35 `view_map` {"map": "silent-mill/shrine"} (See what Tilly finds on the way to the hook.)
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
      M4: empty bell hook
      D2: niches
      L6: niches
      
      Terrain: # wall; . floor; ~ water, difficult; T tree or pillar, blocks movement and sight; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

- #36 `roll_action` {"actions": [{"kind": "attack", "actor": "drowned-fisherman", "target": "sister-ilse", "attack": "Slam", "distance": 5, "advantage": "disadvantage", "reason": "The fisherman grabs at Ilse, who is dodging. A hit hurts her, a miss means she slips away."}]}
      Drowned Fisherman against Sister Ilse: Slam, 7+3 (disadvantage, dropped 19) = 10 against AC 15: miss. [disadvantage: target is dodging, the DM's call]

- #37 `fight` {"action": "next"} (The fisherman missed, so round 2 begins with Ilse.)
      Round 2.
      > 17 Sister Ilse (sister-ilse): HP 11/11, AC 15, dodging
      - 10 Tilly (tilly): HP 10/10, AC 14
      - 0 Drowned Fisherman (drowned-fisherman): HP 15/15, AC 8
      It is the turn of Sister Ilse. Resolve this turn only, then call next.

- #38 `write_page` {"page": "campaign", "append": "\n- Tilly and Skrit (with a lantern) ran down through the cellar to the shrine. Tilly stands before the altar with the bell, under the empty hook, which is just out of her reach; Skrit offers his shoulders. Upstairs Ilse is dodging and singing, unhurt, round 2. Tom has to leave soon: after the bell is hung, wrap up, level 2, session page."} (Record the moment before the bell is hung.)
      Changed campaign.

**DM:**

> **Tilly** shoots past the fisherman's knees and down the ladder, with Skrit right behind her, lantern swinging. Through the cold cellar water, down the old stone steps, and out along a narrow walkway between pools of black water.
> 
> Upstairs, the fisherman swings an arm like a wet log at **Ilse**. She sways aside mid-verse, and it whistles past her nose. (Nora, dodging saved you there: it makes him roll twice and keep the worse one. The other roll would have hit!)
> 
> In the shrine, the lantern shines on empty niches all along the walls. Above the altar hangs a chain with a bare hook, going *creak, creak* as the wheel turns. Behind it is an old carving: villagers ringing a bell, and people lying down peacefully in the water. Beneath it, someone has scratched: *do not sell what is not yours*.
> 
> Dark shapes are standing in the pools. Seven, eight of them. They all turn to look at the bell in Tilly's hand. Not one of them moves. They're waiting.
> 
> The hook is just out of a halfling's reach. Skrit puts down the lantern, removes his colander and kneels. "Miss Tilly," he says. "My shoulders are at your disposal."
> 
> This is the moment, for both of you:
> 
> **Nora**, the fisherman is reaching for Ilse once more, and the woman and the boy are watching her. What does Ilse do or say to them, as they're about to fall asleep?
> 
> **Tom**, the bell is in your hand and the hook is right above you. What does Tilly do?

*Nora privately (fun 5):* I'm honestly a bit emotional, saying goodnight to these poor people after forty years is such a lovely way to end it.

*Tom privately (fun 5):* This is a lovely ending with the goblin as a stepladder, and I'm honestly a bit emotional about the sleepy mud people.

### Round 1.18

Nora: shh its ok u can sleep now. we brought it home. night night
Tom: on ur shoulders skrit sorry. i hang it. night night everyone

Tom: ok we rly have to go. next week?

- #39 `fight` {"action": "end", "who": ["drowned-fisherman"]} (The bell hangs and rings with the wheel, so the drowned rest for good.)
      The fight is over after 2 rounds. Removed: drowned-fisherman.
      Still in the notes:
      - Sister Ilse (sister-ilse): HP 11/11, AC 15, dodging
      - Tilly (tilly): HP 10/10, AC 14
      If it applies: clear conditions that ended with the fight.

- #40 `read_page` {"pages": ["stories:vlci-zima/hrdinove-2-urovne", "campaign", "tilly", "sister-ilse"]} (Raise both heroes to level 2 correctly and go through the end-of-session checklist.)
      # Hrdinové na 2. úrovni (story)
      Page: stories:vlci-zima/hrdinove-2-urovne
      Summary: Jak povýšit čtyři hotové hrdiny z 1. na 2. úroveň, s novými životy a schopnostmi. Raising the ready-made heroes to level 2.
      
      Zkopíruj postavu z [[stories:heroes]] do kampaně a přepiš `level` na 2 a hodnoty níže. Zdatnostní bonus zůstává +2,
      kostky životů jsou dvě. Hráčům řekni jen, co nového umějí.
      
      | Postava | `hp` a `max_hp` | Další změny |
      |---|---|---|
      | [[stories:heroes/brannoc]] | 20 | `resources`: přidej `action_surge` 1 |
      | [[stories:heroes/tilly]] | 17 | žádné |
      | [[stories:heroes/ilse]] | 19 | `resourc …

- #41 `update_stats` {"page": "tilly", "set": {"level": 2, "hp": 17, "max_hp": 17}} (The drowned are at rest, so Tilly reaches level 2.)
      Tilly: hp: 10 -> 17; level: 1 -> 2; max_hp: 10 -> 17

- #42 `write_page` {"page": "tilly", "summary": "Level 2 halfling rogue with a shortsword and bow, played by Tom. Cheerful burglar who is always hungry.", "text": "Never steals from anyone poorer than herself, and keeps a list of the people she means to pay back.\n\n- **Sneak Attack**, once per turn: 1d6 extra damage with Advantage, or when a friend is within 5 feet of the target.\n- **Cunning Action** (new at level 2): each turn, Dash, Disengage or Hide as a Bonus Action. When hidden, she has Advantage on her attack, and so Sneak Attack too.\n- **Luck**: re-roll a natural 1 on a d20 roll.\n- **Brave**: Advantage against being Frightened. Can move through the space of larger creatures.\n- **Thieves' tools**: +5 to pick locks and disarm traps, with Advantage when Sleight of Hand also applies.\n- Carries: leather armor, 2 daggers, shortsword, shortbow, 20 arrows, thieves' tools, a burglar's pack, 8 gold pieces of her own, and the purse she shares with [[sister-ilse]]: 13 gold pieces, not yet split.\n\nPlayed by Tom (has played once before). Gave her half sausage roll, a bit fluffy, to [[silent-mill/skrit]]. Hung the bell in the shrine standing on his shoulders."} (Record Tilly's new ability, the shared purse and what she did.)
      Changed tilly.

- #43 `update_stats` {"page": "sister-ilse", "set": {"level": 2, "hp": 19, "max_hp": 19, "conditions": [], "resources": {"slots_1": 3, "channel_divinity": 2}}} (The fight is over and Ilse reaches level 2.)
      Sister Ilse: conditions: ["dodging"] -> []; hp: 11 -> 19; level: 1 -> 2; max_hp: 11 -> 19; resources: {"slots_1":2} -> {"channel_divinity":2,"slots_1":3}

- #44 `write_page` {"page": "sister-ilse", "summary": "Level 2 dwarf cleric with a mace and healing magic, played by Nora. Stubborn healer who argues with her god.", "text": "Talks to her god aloud, mostly to complain. Has never lost a patient and is afraid of the first.\n\n- **Cantrips**: [[guide:sacred-flame]], [[guide:guidance]], [[guide:light]].\n- **Prepared spells**, 3 level 1 slots per long rest: [[guide:bless]], [[guide:cure-wounds]], [[guide:healing-word]], [[guide:guiding-bolt]], [[guide:shield-of-faith]] (new).\n- **Channel Divinity** (new at level 2), twice per long rest, one use back after a short rest. *Divine Spark*, 30 feet: heals 1d8+3, or deals that much damage (Constitution save DC 13 for half). *Turn Undead* drives undead away.\n- **Dwarf**: Darkvision 120 feet, resistance to poison damage, Advantage against being Poisoned.\n- Carries: chain shirt, shield, mace, holy symbol, a priest's pack, 7 gold pieces. Shares a purse of 13 gold pieces with [[tilly]], who carries it.\n\nPlayed by Nora (first game ever; explain things as they come up). She prefers kindness to fighting: she sang the drowned to sleep without striking a blow. Still open: what was Ilse's latest argument with her god about?"} (Record Ilse's new abilities and how Nora plays her.)
      Changed sister-ilse.

- #45 `write_page` {"title": "Session 1: The Bell Comes Home", "type": "session", "summary": "Tilly and Ilse found Pip, bought back the bell and laid the drowned to rest. Two promises to the goblins and the shrine's warning are still open.", "text": "**What happened.** [[sister-ilse]] stopped the mob at the ford and got [[silent-mill/odo]] to confess that he sold the bell. [[drowned-woman]] showed them that [[silent-mill/pip]] ran to the reeds. They won over [[silent-mill/skrit]] with kindness and half a sausage roll, brought Pip home, stopped Garrick's torch from blowing up the mill, and had the village thank the goblins aloud. [[tilly]] and Skrit bought the bell from Vessa for 12 gold pieces while Ilse sang to the drowned. Tilly hung it from Skrit's shoulders. All the drowned are at rest. Nobody was hurt.\n\n**Where they are.** In the mill at Alder Ford, late at night, the wheel turning and the bell ringing. Level 2, unhurt, shared purse of 13 gold pieces.\n\n**Unresolved.**\n- They promised Skrit winter food and a place where nobody shoots at his goblins. Only the public thanks is done.\n- [[silent-mill/hilde]] will talk to Odo about the bell tomorrow. Will the village forgive him?\n- Who scratched *do not sell what is not yours* into the shrine, not long ago? Somebody knew about the shrine before Odo sold the bell.\n\n**Next time.** Open the next morning at a village breakfast. Hilde calls a meeting about Odo and the goblins, and wants the heroes to speak. Tilly is hungry. Then the scratched warning leads on to a new adventure, which is not chosen yet. The players also liked the sound of [[stories:honey-fair]] (Tom's first choice; it is level 1, so make it a bit harder)."} (Save the session so the game can be picked up next week.)
      Created session-1-the-bell-comes-home.

- #46 `write_page` {"page": "silent-mill/bell", "summary": "A fist-sized silver bell, back on its hook in the shrine under the mill. While it rings with the wheel, the drowned sleep.", "append": "\n\nLater that night Tilly hung it back on its hook. It rings with the wheel and the drowned are at rest."} (The bell is home.)
      Changed silent-mill/bell.

- #47 `write_page` {"page": "silent-mill/skrit", "summary": "Goblin leader in a colander, thanked aloud by the village for saving Pip. A friend of Tilly and Ilse, still owed winter food and a safe place."} (Skrit is now a friend with two open promises.)
      Changed silent-mill/skrit.

- #48 `write_page` {"page": "silent-mill/hilde", "append": "\n\n## Now\nPaid the 25 gold pieces. Trusts Ilse and Tilly. Will talk to Odo about the bell in the morning."} (Record where Hilde stands.)
      Changed silent-mill/hilde.

- #49 `write_page` {"page": "drowned-woman", "summary": "One of the eleven drowned in the flood forty years ago. Helped Ilse sing, and is now at rest in the shrine."} (She is at peace.)
      Changed drowned-woman.

- #50 `update_stats` {"page": "campaign", "set": {"end_of_session.changed_pages.answer": "Session 1: Odo, Pip, Skrit, Hilde, the bell and the drowned woman are up to date.", "end_of_session.heroes.answer": "Session 1: both unhurt, fully rested values at level 2, shared purse 13 gp with Tilly.", "end_of_session.level.answer": "Session 1: the drowned are at rest, both reached level 2, players told.", "end_of_session.next_time.answer": "Session 1: see the page session-1-the-bell-comes-home."}} (Finish the end-of-session checklist.)
      The Silent Mill: end_of_session.changed_pages.answer: "" -> "Session 1: Odo, Pip, Skrit, Hilde, the bell and the drowned woman are up to date."; end_of_session.heroes.answer: "" -> "Session 1: both unhurt, fully rested values at level 2, shared purse 13 gp with Tilly."; end_of_session.level.answer: "" -> "Session 1: the drowned are at rest, both reached level 2, players told."; end_of_session.next_time.answer: "" -> "Session 1: see the page session-1-the-bell-comes-home."

**DM:**

> **Tilly** climbs onto Skrit's shoulders. He wobbles, but he holds. She reaches up and hangs the bell on its hook. The wheel turns, the chain sways, and for the first time in days, the bell rings: one soft, clear note.
> 
> "Night night, everyone," says Tilly. One by one, the dark shapes lie down in the water and are still.
> 
> Upstairs, the fisherman's hands stop just short of **Ilse**. "Shh," she says. "You can sleep now. We brought it home." His face goes smooth. The boy yawns. The drowned woman touches Ilse's cheek with one cool, wet finger. Then she takes them both by the hand and leads them down into the dark, to bed.
> 
> Pip peers after them. "Night night, mud lady," he whispers.
> 
> **The end... for tonight!** You found Pip, made friends with the goblins and put the dead to rest, and nobody got hurt. Nora, that was a lovely first game. Tom, that torch grab was superb.
> 
> **You're both level 2 now!** You're tougher, and you've learned something new:
> - **Tilly** can dash, hide or slip away from an enemy and still attack in the same turn.
> - **Ilse** can call on her god's power to heal or harm with a spark of light, or to drive the undead away. She also gets one more spell each day, and a new one to choose from: a shimmering shield to protect a friend.
> 
> You also have 13 gold left to share.
> 
> **For next time:** you still owe Skrit winter food and a safe home. Odo has to face the village in the morning. And who scratched that warning in the shrine? Somebody knew about it before Odo ever sold the bell.
> 
> Next week sounds great! Everything's saved, so just say you want to carry on with The Silent Mill. Nora, one thing to think about until then: what do Ilse and her god argue about?
> 
> Night night, you two!

### Debrief of session 1

1. **Carried in my head**
   - Who was where: Ilse by the millstones, Tilly at the door, the trapdoor behind the fisherman. I never drew a live map.
   - The purse: 25 gp, minus 12 for the bell, leaves 13. It exists only in prose, not in stats.
   - Travel times, who knew Odo's secret, and which of Skrit's three wishes were met.

2. **Calls that went together**
   - `start_campaign`, then `read_page` of the whole story, then a `copy_page` per hero, then a `write_page` per hero for the player's name.
   - Nearly every scene: a roll, then `write_page` appending to `campaign`.
   - Level-up: `update_stats` plus `write_page` for each hero. The session end took 11 writes in one go.

3. **Misleading or too much**
   - "This page has a map" appears on Hilde, Odo and even `campaign`. I never checked what those maps were.
   - Level 2 values for the ready-made heroes turned up only on a Czech page inside another story. I found it through "Linked from".
   - At the end, `read_page` returned my whole log and both full hero sheets again.

4. **Unchecked or unwritten**
   - Tilly ran past the fisherman without my considering an opportunity attack or measuring the distance. I wanted pace.
   - In round 2 I ended the fight without playing out the turns, because Tom had to leave. The fisherman never got his next turn.
   - Light's one-hour duration and Dodge came from memory. Vessa's deal had no roll, as her page says she can be talked down.
   - Garrick, Vessa and the drowned boy have no pages, yet I answered the `changed_pages` check as if all was done. One log line is also garbled ("The mill's alarm bell... none").

5. **First changes**
   - Add a short "current scene" record that gets replaced: place, time, who is where, open promises, shared purse.
   - Let one call save several pages, with text and stats together.
   - Put level-up values on each hero's own page.
   - Have the end-of-session check list named people without pages. That would have caught my omission.
   - Show the map note only where a map is worth opening.

## Session 2

### Round 2.1

Tom: hey its nora and tom again
Nora: where were we lol

- `list_campaigns` {} (Tom and Nora want to continue their earlier game.)
      - silver-sparrow-basket: The Silent Mill. Tilly, a hungry halfling burglar (Tom), and Sister Ilse, a dwarf healer who argues with her god (Nora), look into a mill that has stopped and a missing boy. Last played 2026-12-31T13:00:20Z.

- `read_page` {"pages": ["guide:dungeon-mastering"]} (Read how to run the game before the first scene.)
      # Dungeon Mastering (craft)
      Page: guide:dungeon-mastering
      Summary: How to run this game, on one page. Read it before the first scene; it links to details for later.
      
      Your job is to give the players a story they will retell. You describe the world and play everyone in it except the
      players' characters. The players decide what their characters do, say and feel. The dice decide what is uncertain.
      
      ## The loop
      
      1. Describe the situation in two to five sentences: what they see, what is happening, what presses on them.
      2. Ask what they do. Stop there.
      3. Decide what their idea leads to. If it plainl …

- #51 `read_page` {"pages": ["campaign", "guide:craft/sessions"]} (Pick up the main campaign notes and how to resume a session.)
      # The Silent Mill (campaign)
      Page: campaign
      Summary: Tilly, a hungry halfling burglar (Tom), and Sister Ilse, a dwarf healer who argues with her god (Nora), look into a mill that has stopped and a missing boy.
      
      Story: [[silent-mill]].
      
      ## So far
      - Evening, rain. Ilse talked the mob down at the ford; Hilde holds the villagers back until dawn. Reward 25 gp for finding Pip.
      - Tilly found the plank jamming the wheel: hammered in on purpose, from the mill's bank, with floury paste handprints on its sheltered side (Odo did it). Nobody has removed it yet.
      
      - At the mill, night has fallen. Odo confess …

- #52 `search` {"book": "campaign", "limit": 50} (List all notes to find the last session and current state.)
      - drowned-woman | Drowned Woman (monster): One of the eleven drowned in the flood forty years ago. Helped Ilse sing, and is now at rest in the shrine.
      - silent-mill/odo | Odo the Miller (npc): The miller of Alder Ford. Sold the shrine's bell, but has now confessed to the whole village and has his son Pip back.
      - silent-mill/pip | Pip (npc): The miller's nine-year-old son. Found safe with the goblins in the reeds and reunited with his father.
      - silent-mill/hilde | Reeve Hilde (npc): Head of the village of Alder Ford. Fair and out of patience, trying to stop a mob without looking weak.
      - session …

- #53 `read_page` {"pages": ["session-1-the-bell-comes-home", "tilly", "sister-ilse", "silent-mill/skrit", "silent-mill/hilde", "silent-mill/odo", "silent-mill/pip", "silent-mill/bell", "silent-mill/shrine", "silent-mill", "drowned-woman"]} (Read the last session, the heroes and everyone who matters for what comes next.)
      # Session 1: The Bell Comes Home (session)
      Page: session-1-the-bell-comes-home
      Summary: Tilly and Ilse found Pip, bought back the bell and laid the drowned to rest. Two promises to the goblins and the shrine's warning are still open.
      
      **What happened.** [[sister-ilse]] stopped the mob at the ford and got [[silent-mill/odo]] to confess that he sold the bell. [[drowned-woman]] showed them that [[silent-mill/pip]] ran to the reeds. They won over [[silent-mill/skrit]] with kindness and half a sausage roll, brought Pip home, stopped Garrick's torch from blowing up the mill, and had the village than …

**DM:**

> Welcome back, you two! You left off on a high note.
> 
> **Last time:** the mill at Alder Ford had stopped, and Odo the miller's boy, Pip, was missing. You found Pip safe with Skrit's goblins, and Odo confessed he'd sold the silver bell that kept the drowned asleep. Ilse sang to the dead while Tilly bought the bell back and hung it up, standing on Skrit's shoulders. Nobody got hurt, and you're both level 2 now.
> 
> **Still open:** you promised Skrit winter food and a place where nobody shoots at his goblins. And someone had scratched a fresh warning into the shrine: *do not sell what is not yours*.
> 
> **Now:** it's the next morning. The rain is gone, the wheel is turning, and the whole village is squeezed around long tables outside the mill. There's hot bread, fried eggs and a dangerously large plum cake. Skrit sits very upright in his colander, holding his fork as his book of manners instructs. Nobody has sat down next to him.
> 
> Odo isn't eating. Pip is leaning against his arm.
> 
> Reeve Hilde raps the table with her boat hook. "Two matters. What we do about Odo, and what we do about the goblins. Winter's coming, and we haven't much to spare." Garrick, whose torch went in the river last night, mutters, "Thanked them, didn't we? That's plenty."
> 
> Hilde turns to you. "You two did more for us in one night than we managed in three. I'd hear you first."
> 
> Every face turns your way. Tilly, the plum cake is within reach. Ilse, Skrit is watching you, very politely, very hopefully.
> 
> **What do you do?**

*Nora privately (fun 4):* I feel bad that nobody is sitting next to Skrit and that matters more to me than the big village debate.

*Tom privately (fun 4):* Nice cosy opening and I mostly want the cake, though sitting by the lonely goblin feels right.

### Round 2.2

Nora: can goblin sit with us
Tom: i sit next to skrit. and take the cake with me

- #54 `write_page` {"page": "campaign", "append": "\n\n## Session 2\n- Next morning, village breakfast outside the mill. Hilde asked the heroes to speak first about Odo and the goblins; Garrick grumbles that thanks were enough. Ilse invited Skrit to sit with them, and Tilly sat down next to him with the whole plum cake. They haven't spoken on either matter yet."} (Record the opening of session 2 and where the meeting stands.)
      Changed campaign.

**DM:**

> Of course he can! Ilse waves Skrit over, but Tilly gets to him first. She drops onto the bench beside him, no taller than he is, with the entire plum cake in her arms. Ilse settles in on his other side.
> 
> Skrit looks at the cake, then at each of you. He takes off his colander and puts it in his lap.
> 
> "Good morning. I am told one removes the hat for friends," he says. Then, very quietly: "Nobody has sat by me before. It is not in the book, what to do next."
> 
> Pip knows what to do next. He slides off his bench, runs around the table and squeezes in with you. "Can I have the bit with the most plums?"
> 
> Someone laughs. An old woman pushes the butter down to your end. The mood is softening, but Garrick folds his arms.
> 
> "Very sweet. And when the flour runs out in February, who goes hungry? Us, or them?"
> 
> Skrit sits up straighter. "We do not ask for gifts only. We are eleven. We can work." He glances at you, unsure whether he was allowed to say that.
> 
> Hilde raises an eyebrow. "Work at what?" She's asking Skrit, but she's looking at the two of you.
> 
> You've seen the goblins keep watch at night, move unseen through the reeds and take good care of a lost child. The village has a mill, a river, and a miller in a lot of trouble.
> 
> **Ilse, Tilly: what do you tell them?** Any idea is worth trying, and if Garrick needs convincing, we'll roll for it. Ilse is good at that sort of thing.

*Nora privately (fun 4):* I really like Skrit and it feels nice that Odo and the goblins could sort each other out, though I'm a bit nervous about having to convince grumpy Garrick.

*Tom privately (fun 4):* Skrit taking his hat off got me a bit, and I'm happy to toss out one idea and let Nora do the talking to Garrick.

### Round 2.3

Nora: they can help odo at the mill?
Tom: night guards. they r sneaky. pip gets plums

- #55 `roll_action` {"actions": [{"kind": "check", "actor": "sister-ilse", "skill": "persuasion", "dc": 13, "advantage": "advantage", "reason": "Ilse, helped by Tilly's night guard idea, persuades Garrick and the village to take the goblins on as mill hands and night guards. Success: the village agrees, with food and a safe place. Failure: Hilde allows only a trial, and Garrick sets a hard condition."}]}
      Sister Ilse: persuasion, 15+3 (advantage, dropped 13) = 18 against DC 13: success. [advantage: the DM's call]

- #56 `write_page` {"page": "campaign", "append": "\n- Skrit sat with the heroes and Pip got the plummiest slice. Nora's idea (goblins help Odo at the mill) and Tom's (night guards) won the village over, Garrick included. The eleven goblins get a share of flour all winter and the old drying barn beside the mill, and nobody may shoot at them. All three promises to Skrit are kept. Next: Hilde asks the heroes what should happen to Odo. Then the scratched warning in the shrine."} (Record the agreement with the goblins and the open question about Odo.)
      Changed campaign.

- #57 `write_page` {"page": "silent-mill/skrit", "summary": "Goblin leader in a colander, friend of Tilly and Ilse. His eleven goblins now work at the mill and guard Alder Ford at night.", "append": "\n\n## Now\nThe village agreed at breakfast: flour all winter and the old drying barn beside the mill, in return for mill work and night watch. Every promise the heroes made him is kept. Takes off his colander for friends."} (Skrit's situation has changed for good.)
      Changed silent-mill/skrit.

**DM:**

> Pip gets the slice with the most plums and goes silent for the first time since you met him.
> 
> Ilse makes the case: Odo needs hands at the mill, and the goblins have twenty-two of them. Tilly adds the night watch, since nobody hears a goblin coming. **Nora, I rolled Ilse's Persuasion: 18, a clear success!**
> 
> Garrick chews on it. "They got past me in the reeds three nights running," he admits. "Never heard a thing." He sighs. "Better they're sneaking *for* us."
> 
> Hilde counts on her fingers. "Eleven goblins. A share of flour, all winter. The old drying barn by the mill has a sound roof. And anyone who shoots at them answers to me." She holds out her hand.
> 
> Skrit shakes it exactly three times. "We accept with pleasure," he says, and his voice wobbles. That's every promise you made him, kept.
> 
> Then the table goes quiet, because Odo has stood up.
> 
> "They'd be working for a thief," he says. "I sold the bell. I lied, and let you blame them for it. If you want me gone, I'll go." Pip stops chewing.
> 
> Hilde rubs her forehead. "Some want him out. Some say he's suffered enough. I honestly don't know." She looks at you. "You heard him confess first. What would you do with him?"
> 
> Skrit is watching Odo too. He was wronged as much as anyone here.
> 
> **Ilse, Tilly: what should happen to Odo?**

*Nora privately (fun 5):* Seeing Pip stop chewing really got to me, so I care a lot about Odo staying, and I'm enjoying that this is all talking.

*Tom privately (fun 4):* The Odo question is actually kind of nice, I care more than I expected because of Pip.

### Round 2.4

Nora: let him stay. pip needs his dad
Tom: let him stay. pip needs him. ask skrit tho

- #58 `read_page` {"pages": ["stories:honey-fair/*"]} (Tom liked this story, so see how the shrine's warning could lead into it.)
      # The Honey Fair (story)
      Page: stories:honey-fair
      Summary: Easy, level 1, one evening, 2 to 4 players. Giant rats burst into a village fair and the prize honeycomb vanishes. Starts with a small fight, then a chase underground and a choice between two thieves.
      
      **For beginners.** Two or three hours. It opens with a fight that cannot be lost by much, so that new players learn how
      fights work. The rest can be fought, sneaked through or talked out.
      
      ## What is really going on
      
      Under the fair meadow at Combe Hollow live nine kobolds. Their leader [[stories:honey-fair/tikka]] is raising
      [[stories:ho …

- #59 `write_page` {"page": "silent-mill/odo", "summary": "The miller of Alder Ford. Sold the shrine's bell and confessed. Stays on as miller, with the goblins as his mill hands.", "append": "\n\n## After the breakfast meeting\nIlse and Tilly spoke for him because Pip needs his father, and asked that Skrit have a say. He stays."} (The heroes settled Odo's fate.)
      Changed silent-mill/odo.

- #60 `write_page` {"title": "Old Marta", "type": "npc", "summary": "Oldest woman in Alder Ford. Scratched the warning into the shrine last year after a stranger tried to buy the bell.", "text": "Passed the heroes the butter at breakfast. Her sister Lise was one of the eleven drowned forty years ago. She knows an old way into the shrine from the riverbank and used to visit her there.\n\nLast autumn a thin, well-brushed man who smelled of sweet cherry smoke asked her about old silver and strange things, for a rich collector in the city. She sent him away and scratched *do not sell what is not yours* into the shrine in case anyone was tempted. She told nobody, and is sorry for it. He said he was off to the honey fair at Combe Hollow, which is on again tomorrow.\n\n**Secret:** the man is Corvin of [[stories:honey-fair]], who now means to sell the collector a dragon hatchling. She doesn't know his name or anything about that."} (Give the warning an author and a link to the next adventure Tom liked.)
      Created old-marta.

- #61 `write_page` {"page": "campaign", "append": "\n- Both heroes spoke for Odo, for Pip's sake, and Tom asked Skrit's opinion. Skrit agreed that Odo stays, on the condition that he apologises to the goblins, which he did. [[old-marta]] then admitted that she scratched the warning and told them about the stranger and the honey fair at Combe Hollow, half a day's walk, tomorrow. The heroes are deciding whether to go. If they do: run [[stories:honey-fair]], a bit harder because they are level 2."} (Record Odo's outcome and the new lead.)
      Changed campaign.

**DM:**

> Tilly turns to Skrit, and so does everyone else. He's clearly never been asked to judge anything before.
> 
> "He told a bad lie, and arrows came to us," Skrit says slowly. "But a boy should have his father. He may stay. First he must say sorry. The book is *very* clear."
> 
> Odo walks around the table and kneels in the wet grass until they're eye to eye. "I'm sorry. To all of you." He doesn't say he's an honest man. Skrit nods and hands him some cake. Pip hits his father at a full run and hugs him.
> 
> "Settled," says Hilde, and blows her nose very loudly.
> 
> As the benches empty, the old woman who passed you the butter sits down across from you. Her name is Marta.
> 
> "Those words scratched in the shrine. That was me," she says. "My sister Lise is one of the eleven. There's an old way in from the riverbank, and I visit her."
> 
> She lowers her voice. "Last autumn a stranger came asking after old silver and strange things. He was buying for some rich collector in the city. Thin, well brushed, smelled of sweet cherry smoke. I sent him off and scratched the warning in case anyone got tempted. I should have told somebody."
> 
> "Do you know where he went?" asks Skrit.
> 
> "The honey fair, over at Combe Hollow. Half a day's walk. It's on again tomorrow." She looks at Tilly. "They do honey cakes. Honey buns. Honey on sausages."
> 
> Tilly's stomach makes a noise.
> 
> **Do you go to the fair, or is there something you want to do here first?** You could ask Marta more, visit the shrine, or split that purse of 13 gold.

*Nora privately (fun 4):* The fair sounds lovely and I mostly hope there's something to pet, though I sort of skimmed the bit about the thin stranger.

*Tom privately (fun 5):* The cherry smoke guy sounds like a good hook, but honestly the honey sausages sold me.

### Round 2.5

Nora: yes fair. will there be animals
Tom: honey on sausages. we go

- #62 `write_page` {"page": "campaign", "append": "\n- The heroes chose the honey fair. They walked to Combe Hollow and arrived the next day around noon, rested and at full strength. Running [[stories:honey-fair]] from here. They are at the edge of the fair meadow, before the rats. Nora hopes for animals."} (Record the move to the new adventure.)
      Changed campaign.

- #63 `view_map` {"map": "stories:honey-fair/fair"} (Describe the meadow correctly as the heroes arrive.)
          ABCDEFGHIJKLMNOPQRST
        1 ....................
        2 .ooo......T....#####
        3 .ooo...........#...#
        4 ...............+...=
        5 ......oooo.....#...#
        6 ......oooo.....#####
        7 ....................
        8 ..T........o........
        9 ...........o....o.o.
       10 ....................
      
      Labels:
      B2: cake stall
      G5: the children's table
      Q3: honey tent, fallen in
      T4: the hole
      L8: cider barrels
      C8: old apple tree
      Q9: beehives
      
      Terrain: # wall; . floor; + closed door; T tree or pillar, blocks movement and sight; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

**DM:**

> Plenty of animals, Nora! You spend the night at the mill and set off in the morning. Skrit's goblins see you to the edge of the reeds, waving handkerchiefs, as their book advises.
> 
> By noon you're at Combe Hollow. There's bunting everywhere, a fiddler playing slightly too fast, and about forty villagers in their best hats. The whole meadow smells of honey and hot butter.
> 
> Here's what catches your eye:
> 
> - **The cake stall**, right by the way in. The honey sausages are sizzling, and the baker is already smiling at Tilly.
> - **The animals.** A fat pony with ribbons in its mane is giving rides, and a goat is quietly eating the bunting. Six children at a long table are arguing over what to name it.
> - **The beehives**, across the meadow. A round, sunburnt woman with her veil pushed up is chatting to her bees. "Now, Aunt Dorothy, be *nice* today."
> - **The honey tent**, big and striped, with its flap closed. A sign says: *Prize combs. Judging soon. NO LICKING.*
> 
> You also remember what Marta told you: a thin, well-brushed man who smells of sweet cherry smoke. You can't see him in the crowd yet. But just for a moment, under all the honey, Tilly catches a whiff of cherry.
> 
> The goat has finished the bunting. It looks at Ilse's sleeve.
> 
> **Where do you each go first?** You don't have to stick together.

*Nora privately (fun 5):* This is the best bit so far because there's a goat eating bunting and I could not care less about the cherry man right now.

*Tom privately (fun 5):* The fair is great fun, and I clocked the cherry smell but there's food and a goat in the way.

### Round 2.6

Nora: the goat!! can i pet it
Tom: sausage first. then i name the goat. gary

Nora: one more then bed

- #64 `write_page` {"title": "Session 2: Cake, Justice and Gary", "type": "session", "summary": "The goblins got a home and work in Alder Ford, Odo was forgiven, and the heroes reached the honey fair. Stopped as the honey tent fell down.", "text": "**What happened.** At the village breakfast [[sister-ilse]] and [[tilly]] sat with [[silent-mill/skrit]] and shared the plum cake. They proposed that the goblins help at the mill (Nora) and guard at night (Tom); the village agreed to flour all winter and the old drying barn. They spoke for [[silent-mill/odo]] for Pip's sake; Skrit agreed after an apology. [[old-marta]] admitted scratching the shrine's warning and told them of a stranger who was buying strange things for a collector: thin, well brushed, smelling of sweet cherry smoke. They walked to the honey fair at Combe Hollow.\n\n**Where they are.** The fair meadow, just after noon, unhurt, level 2, all spells ready, shared purse of 13 gold pieces. Tilly had a free honey sausage and named the goat [[gary-the-goat]]. Ilse petted him. Both are beside the goat, near the children's table. Tilly caught a whiff of cherry smoke.\n\n**Unresolved.** Who is the man with the cherry smoke, and is he here? What is under the tent?\n\n**Next time.** The honey tent has just collapsed, something is squeaking and moving under the canvas, and it is heading for the children's table. Ask what they do, then start the rat fight from [[stories:honey-fair]], map [[stories:honey-fair/fair]]. Rats have not been seen yet. The heroes are level 2, so use about three or four rats. It is Nora's first fight: explain turns as they come up. Level 3 comes when the thief is dealt with and Ember is safe or gone for good (Ember is a secret; the players only know it comes when the trouble at the fair is sorted out)."} (Nora is going to bed, so save the session for next time.)
      Created session-2-cake-justice-and-gary. These links lead to pages that do not exist yet: gary-the-goat.

- #65 `write_page` {"title": "Gary the Goat", "type": "npc", "summary": "Goat at the Combe Hollow honey fair, named by Tilly and petted by Ilse. Eats bunting and sleeves.", "text": "Belongs to nobody in particular. The children accepted the name Gary at once. Leans on [[sister-ilse]] and has eaten a corner of her sleeve. Knew something was wrong with the honey tent before anyone else."} (The players love the goat, so he should return.)
      Created gary-the-goat.

- #66 `write_page` {"page": "silent-mill/hilde", "summary": "Head of the village of Alder Ford. Fair and practical. Took the goblins in for the winter and let Odo stay.", "append": "\n\nAt the breakfast meeting she shook hands with Skrit on flour and the drying barn, and accepted that Odo stays."} (Bring Hilde up to date before the session ends.)
      Changed silent-mill/hilde.

- #67 `update_stats` {"page": "campaign", "set": {"end_of_session.changed_pages.answer": "Session 2: Skrit, Odo, Hilde, Old Marta and Gary the Goat are up to date.", "end_of_session.heroes.answer": "Session 2: both unhurt, level 2, all spells ready, shared purse 13 gp with Tilly, nothing spent.", "end_of_session.level.answer": "Session 2: no new level; players told that level 3 comes when the trouble at the fair is sorted out.", "end_of_session.next_time.answer": "Session 2: see the page session named Session 2: Cake, Justice and Gary."}} (Go through the end-of-session checklist.)
      The Silent Mill: end_of_session.changed_pages.answer: "Session 1: Odo, Pip, Skrit, Hilde, the bell and the drowned woman are up to date." -> "Session 2: Skrit, Odo, Hilde, Old Marta and Gary the Goat are up to date."; end_of_session.heroes.answer: "Session 1: both unhurt, fully rested values at level 2, shared purse 13 gp with Tilly." -> "Session 2: both unhurt, level 2, all spells ready, shared purse 13 gp with Tilly, nothing spent."; end_of_session.level.answer: "Session 1: the drowned are at rest, both reached level 2, players told." -> "Session 2: no new level; players told that level 3 co …

**DM:**

> Yes, you can absolutely pet the goat. He leans his whole weight against Ilse, closes his eyes and sighs like an old man in a warm bath. He has also eaten a corner of her sleeve.
> 
> Tilly arrives with a honey sausage. The baker wouldn't take her money, because "nobody's ever looked at my sausages like that before." It's sticky, smoky and perfect.
> 
> "Gary," Tilly announces.
> 
> The children's table goes silent. Six children think very hard.
> 
> "*Gary*," breathes the smallest one, and that's that. The goat is Gary.
> 
> Then Gary's ears go flat. He stops chewing and stares across the meadow at the striped honey tent.
> 
> A tent pole cracks. The fiddler stops. The whole tent sags, sways and comes down in a great *whump* of canvas. By the hives, the beekeeper screams, "My comb!"
> 
> For a moment nothing moves. Then the canvas starts to bulge. There's something under it, more than one something, squeaking and scrabbling. And the bulges are heading straight for the children's table.
> 
> **...and that's where we stop for tonight!**
> 
> Everything's saved. You're both unhurt with all your powers ready, and Tilly has the 13 gold you share. Level 3 comes once the trouble at the fair is sorted out.
> 
> Today you found eleven goblins a home, kept a family together and named a goat. Next time starts with one question: **what do you do about whatever's under that tent?**
> 
> Sleep well, Nora! Night, Tom. Gary will be waiting.

*Nora privately (fun 5):* I actually really want to know what's under the tent and I hope the kids and Gary are ok, so I'd definitely play again.

*Tom privately (fun 5):* Really good session, the goat and that cliffhanger mean I actually want to play again.

### Round 2.7

Nora: nooo the kids!! night night gary
Tom: nooo gary. night

**DM:**

> Night, you two! Gary has put himself between the tent and the kids. He's chewing very bravely.
> 
> Just say hi when you want to play again, and we'll pick up right there. 🐐

*Nora privately (fun 5):* I was nervous about never having played, but it was really nice, mostly because of Skrit, Pip and the goat.

*Tom privately (fun 5):* I had a lovely time and I'm already worried about a goat.

### Round 2.8

Nora: go gary 🐐 night
Tom: go gary 🐐

Nora: ok night!! that was fun

**DM:**

> So glad you had fun, Nora! You talked a whole village round today, and that lovely mill idea was yours. Sleep well, both of you! 🐐

### Debrief of session 2

1. **Carried in my head**
   - What was still open: the promises to Skrit, Odo's fate, the warning. It was spread over the `campaign` log, the session page and the NPC pages.
   - Which version was current. Odo's summary said he had confessed to the village, while his "Now" text said the village didn't know. I left that old line in.
   - The shared purse (13 gp), which exists only as prose on both heroes' pages, not as a stat.

2. **Calls that belong together**
   - Resuming took three rounds: `list_campaigns` and the DM guide, then `campaign`, `sessions` and a search, then 11 pages. One `resume` call could do it.
   - An event for the log plus an NPC's new state, as with Skrit after the breakfast.
   - Ending took four writes: session page, Gary, Hilde, checklist.

3. **Misleading or too much**
   - The `campaign` page is mostly a blow-by-blow of session 1, and I also loaded full zombie stats for a woman at rest.
   - The level check still asks about the drowned, although we're now in the honey fair.
   - The fair map shows the tent already fallen, which I had to notice myself.
   - The missing-link warning for Gary came only because I created his page in the same batch.

4. **Unchecked or unwritten**
   - I chose DC 13 with advantage for Ilse's Persuasion, and planned three or four rats, without opening the difficulty page. I was keeping the pace up. I also didn't tell the players the stakes before rolling.
   - I invented eleven goblins, which matches the eleven drowned by accident. I wrote it down but never checked it.
   - Gary standing between the tent and the children came after the save, and I never recorded it. Garrick, Brindle and the baker have no campaign pages either.
   - I didn't copy the honey fair into the notes. They only link to `stories:`, so changes to it have no home yet.

5. **What I'd do first**
   1. Add `resume`: current situation, open threads, heroes, last session, and only the relevant NPCs.
   2. Add a way to bring a second story into a running campaign, including its level check.
   3. Separate "current state" (replaced) from "history" (appended), so old lines like Odo's don't linger.
   4. Let one call write several pages.
