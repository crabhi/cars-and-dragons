# A parent with two children, English, one session: full record

## Session 1

### Round 1.1

Dana: Hi, me and my two kids want to try dungeons and dragons. they are 9 and 12
Leo: i want a sword
Mia: can i be a wizzard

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

- `search` {"book": "stories", "type": "story", "limit": 30} (Find an adventure that suits a family of beginners.)
      - stories:vlci-zima/hrdinove-2-urovne | Hrdinové na 2. úrovni (story): Jak povýšit čtyři hotové hrdiny z 1. na 2. úroveň, s novými životy a schopnostmi. Raising the ready-made heroes to level 2.
      - stories:heroes | Ready-Made Heroes (story): Four level 1 characters for any story, one line each. Copy the chosen ones into the campaign.
      - stories:strasidlo-na-sovinci | Strašidlo na Sovinci (story): Lehký příběh pro začátečníky, 1. úroveň, jeden večer, 2 až 4 hráči. V hradní hospodě straší a hosté utíkají. Jedno strašidlo je falešné a druhé potřebuje pomoc. Easy, level 1, in Czech.
      - stories:glass- …

- `search` {"book": "stories", "type": "character", "limit": 30} (See which ready-made heroes fit a sword fighter and a wizard.)
      - stories:heroes/brannoc | Brannoc (character): Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
      - stories:heroes/fenn | Fenn (character): Level 1 elf wizard with a spellbook. Curious, takes notes on everything and trusts books over people.
      - stories:glass-barrow/ghazra | Ghazra (character): Level 3 orc paladin of the Oath of Devotion with sword and shield. Former bailiff who takes every promise literally.
      - stories:glass-barrow/lucan | Lucan (character): Level 3 tiefling bard of the College of Lore. Former choirboy who reads dead languages and can talk to  …

- `read_page` {"pages": ["guide:craft/sessions", "stories:honey-fair/*", "stories:heroes/brannoc", "stories:heroes/fenn", "stories:heroes/tilly", "stories:heroes/ilse"]} (Check how to open a first session and whether the fair story and these heroes suit a 9 and a 12 year old.)
      # Starting, Stopping and Picking Up a Game (craft)
      Page: guide:craft/sessions
      Summary: How to open the first session, end any session well, and continue a campaign from the notes.
      
      ## A new game
      
      Ask two or three quick things: how many players, how experienced they are, what sort of story they fancy and how long
      they want to play. Suggest one or two stories in a sentence each, without spoilers.
      
      Beginners should be playing within a few minutes. Offer the story's ready-made characters, each in one line about who
      they are, not what their numbers are. Copy the chosen ones into the campaign with t …

**DM:**

> Hi Dana, Leo and Mia! I'll be your dungeon master: I describe the world and play everyone you meet, you tell me what your heroes do, and I roll the dice. You don't need to know any rules.
> 
> **Leo, yes, you get a sword.** A huge one! You could be Brannoc, a retired soldier in chain mail who can't stand unfairness.
> 
> **Mia, yes, you can be a wizard.** You could be Fenn, a curious elf who throws bolts of fire, can put enemies to sleep, and got kicked out of magic school for reading the wrong books.
> 
> **Dana, are you playing too?** I hope so! You could be:
> - **Sister Ilse**, a stubborn dwarf who heals her friends and argues with her god
> - **Tilly**, a cheerful halfling burglar, as small as a child and always hungry
> 
> You can all change your hero's name and make them a girl or a boy, as you like.
> 
> **Now pick an adventure:**
> 1. **The Honey Fair:** You're enjoying a village fair when giant rats burst in and the prize honeycomb vanishes. It's funny, with action right away. I'd start with this one.
> 2. **The Silent Mill:** A mill has stopped, the miller's boy is missing, and everyone blames the goblins. It's more of a mystery.
> 
> Either one takes an evening, about two or three hours, and we can stop anytime and carry on another day. Dana, if anything is too scary for the kids, like spiders or the dark, tell me and I'll leave it out.
> 
> So, what are your heroes called, and is it the fair or the mill?

*Mia privately (fun 4):* I get to be a wizard, which is the best thing, and I really want an animal to pet.

*Leo privately (fun 4):* Huge sword and giant rats sounds good, I just want to start hitting them.

*Dana privately (fun 3):* Too much to read while cooking, but the hungry little burglar and the fair sound easy enough.

### Round 1.2

Mia: can i be a wizard with a cat
Leo: fair!! brannoc
Dana: ok tilly. the fair

- #1 `start_campaign` {"title": "The Honey Fair", "summary": "Brannoc the soldier (Leo), Fenn the elf wizard with a cat (Mia) and Tilly the halfling burglar (Dana) visit the honey fair at Combe Hollow.", "story": "stories:honey-fair"} (The group has chosen the story and heroes.)
      Started. The campaign's ID is scarlet-hare-kettle. Pass it to every call from now on.
      The page "campaign" holds what matters for the whole campaign: {"end_of_session":{"changed_pages":{"answer":"","check":"Does the page of every person, place and item that changed say how things are now, in its summary too? Has everyone new got a page?"},"heroes":{"answer":"","check":"Do the characters' pages have the right hit points, spell slots, conditions, items and gold?"},"level":{"answer":"","check":"If Ember is safe or gone for good and the fair knows who took the honey, everyone reaches level 2. Raise …

- `read_page` {"pages": ["guide:find-familiar", "guide:cat", "guide:giant-rat", "guide:craft/running-fights"]} (Check how a wizard gets a cat and prepare the first fight.)
      # Find Familiar (spell)
      Page: guide:find-familiar
      Summary: Level 1 conjuration spell. You gain the service of a familiar, a spirit that takes an animal form you choose:
      
      Level 1 Conjuration (Wizard)
      Casting Time: 1 hour or Ritual
      Range: 10 feet
      Components: V, S, M (burning incense worth 10+ GP, which the spell consumes)
      Duration: Instantaneous
      
      You gain the service of a familiar, a spirit that takes an animal form you choose: Bat, Cat, Frog, Hawk, Lizard, Octopus, Owl, Rat, Raven, Spider, Weasel, or another Beast that has a Challenge Rating of 0. Appearing in an unoccupied space within range,  …

- `view_map` {"map": "stories:honey-fair/fair"} (See the fair's layout for the opening scene.)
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

- #2 `copy_page` {"from": "stories:heroes/brannoc"} (Leo plays Brannoc.)
      Copied stories:heroes/brannoc to brannoc.

- #3 `copy_page` {"from": "stories:heroes/fenn"} (Mia plays the wizard.)
      Copied stories:heroes/fenn to fenn.

- #4 `copy_page` {"from": "stories:heroes/tilly"} (Dana plays Tilly.)
      Copied stories:heroes/tilly to tilly.

- #5 `copy_page` {"from": "guide:cat", "title": "Fenn's Cat"} (Mia wants a cat, which a wizard can have as a familiar.)
      Copied guide:cat to fenns-cat.

- #6 `write_page` {"page": "fenn", "append": "**Player: Mia (a child).** Asked for a wizard with a cat. Added to the spellbook: [[guide:find-familiar]], also as a ritual. It was cast before the story began, so [[fenns-cat]] is already here. The cat's name and looks are Mia's to choose."} (Record Mia's wish and the spell behind it.)
      Changed fenn.

- #7 `write_page` {"page": "fenns-cat", "summary": "Fenn's magical cat, a familiar. Mia chooses its name and looks.", "append": "Familiar of [[fenn]] ([[guide:find-familiar]]), a fey spirit. Cannot attack, but can scout, distract and help. Fenn can talk to it in thoughts within 100 feet and see through its eyes. At 0 hit points it vanishes and returns when the spell is cast again; it never truly dies."} (Note how the familiar works.)
      Changed fenns-cat.

- #8 `write_page` {"page": "campaign", "append": "**Players:** Dana (parent) plays [[tilly]], Leo plays [[brannoc]], Mia plays [[fenn]]. All beginners; Leo and Mia are 9 and 12, not known who is which. Keep it child-friendly and short. Dana was invited to name anything too scary.\n\n**Opened with:** the tug of war at the fair, the honey tent falling in, three giant rats running for the children's table."} (Remember who plays whom and how we began.)
      Changed campaign.

**DM:**

> Yes, Mia! Fenn's cat is magical. You can talk to each other in your thoughts, and you can even see through its eyes. It can't fight, but it's a brilliant sneak. If it ever gets hurt, it just goes *poof*, and you can call it back later with a spell.
> 
> **🍯 THE HONEY FAIR**
> 
> It's a sunny afternoon in the village of Combe Hollow. A fiddler is playing, and the whole meadow smells of honey cakes.
> 
> **Brannoc**, you're big, strong and hard to hurt. You're in the middle of a tug of war, with half the village pulling against you. Your huge sword is on your back.
> 
> **Fenn**, you're a clever elf with a spellbook under your arm. You're watching from the grass with your cat, who is very interested in somebody's bun.
> 
> **Tilly**, you're no taller than a child, quick and very quiet. You're at the cake stall, and nobody has noticed how many cakes you've had.
> 
> Then, **CRASH!** The big honey tent falls in on itself. Something squeaks under the canvas, and out shoot three rats, **each as big as a dog!** They race straight for the table where six children are eating cakes. The children scream and jump up on the bench.
> 
> Everyone else is climbing onto barrels and carts. You three are the only ones who look ready to help.
> 
> - **Leo**, what does Brannoc do?
> - **Mia**, what does Fenn do? And what's your cat's name, and what does it look like?
> - **Dana**, what does Tilly do?
> 
> You can try anything you like, not just fighting. There's the tug-of-war rope, a tray of very hot buns, and a barrel of cider that looks like it would roll nicely.

*Mia privately (fun 5):* I have a cat called Mittens and there are giant rats, so this is the best and only a tiny bit scary.

*Leo privately (fun 4):* Finally rats, I don't care about the rope or the buns, I want to swing the sword.

*Dana privately (fun 3):* Giant rats going for kids is clear and silly, and the hot buns are an easy thing to pick between stirring dinner.

### Round 1.3

Mia: her name is mittens shes black with white feet. i zap the rat with fire!!
Leo: i hit the rat with my sword
Dana: i throw the hot buns at the rats

- #9 `copy_page` {"from": "guide:giant-rat", "count": 3} (One giant rat for each hero.)
      Copied guide:giant-rat to giant-rat-1, giant-rat-2, giant-rat-3.

- #10 `write_page` {"page": "fenns-cat", "title": "Mittens", "summary": "Fenn's magical cat, a familiar: black with white feet, a she."} (Mia named her cat.)
      Changed fenns-cat.

- #11 `read_page` {"pages": ["guide:fire-bolt", "guide:improvised-weapons"]} (Check Mia's spell and how thrown buns work.)
      # Fire Bolt (spell)
      Page: guide:fire-bolt
      Summary: Cantrip evocation spell. You hurl a mote of fire at a creature or an object within range. Make a ranged spell attack against the target. On a hit, the target takes 1d10 Fire damage.
      
      Evocation Cantrip (Sorcerer, Wizard)
      Casting Time: Action
      Range: 120 feet
      Components: V, S
      Duration: Instantaneous
      
      You hurl a mote of fire at a creature or an object within range. Make a ranged spell attack against the target. On a hit, the target takes 1d10 Fire damage. A flammable object hit by this spell starts burning if it isn’t being worn or carried.
      **Cant …

- #12 `edit_map` {"map": "fair-live", "title": "The Fair Meadow, live", "summary": "Live map of the fight with the rats at the honey fair. The hole behind the tent is not drawn, as nobody has seen it.", "changes": [{"op": "new", "width": 20, "height": 10}, {"op": "reveal", "source": "honey-fair/fair", "from": "A1", "to": "S10"}, {"op": "place", "page": "brannoc", "at": "H8"}, {"op": "place", "page": "fenn", "at": "E7"}, {"op": "place", "page": "fenns-cat", "at": "D7"}, {"op": "place", "page": "tilly", "at": "E3"}, {"op": "place", "page": "giant-rat-1", "at": "L4"}, {"op": "place", "page": "giant-rat-2", "at": "L5"}, {"op": "place", "page": "giant-rat-3", "at": "L6"}]} (Positions matter in this fight.)
      Saved fair-live.
          ABCDEFGHIJKLMNOPQRST
        1 ...................
        2 .ooo......T....####
        3 .ooo4..........#...
        4 ...........5...+...
        5 ......oooo.6...#...
        6 ......oooo.7...####
        7 ...32..............
        8 ..T....1...o.......
        9 ...........o....o.o
       10 ...................
      
      Objects:
      1 = brannoc at H8
      2 = fenn at E7
      3 = fenns-cat at D7
      4 = tilly at E3
      5 = giant-rat-1 at L4
      6 = giant-rat-2 at L5
      7 = giant-rat-3 at L6
      
      Terrain: # wall; . floor; + closed door; T tree or pillar, blocks movement and sight; o furniture or low obstacle, difficult; blank unexplored. One square is 5 feet.

- #13 `fight` {"action": "start", "who": ["brannoc", "fenn", "fenns-cat", "tilly", "giant-rat-1", "giant-rat-2", "giant-rat-3"]} (All three heroes attack the rats.)
      Brannoc: 6+1 = 7
      Fenn: 6+2 = 8
      Mittens: 18+2 = 20
      Tilly: 6+3 = 9
      Giant Rat 1, Giant Rat 2, Giant Rat 3: 18+3 = 21
      
      Round 1.
      > 21 Giant Rat 1 (giant-rat-1): HP 7/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 7/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 12/12, AC 16
      It is the turn of Giant Rat 1, Giant Rat 2, Giant Rat 3. Resolve this turn only, then call next.

- #14 `edit_map` {"map": "fair-live", "changes": [{"op": "place", "page": "giant-rat-1", "at": "I5"}, {"op": "place", "page": "giant-rat-2", "at": "J5"}, {"op": "place", "page": "giant-rat-3", "at": "I7"}]} (Two rats go for the cakes and one for Brannoc's ankles.)
      Saved fair-live.
      giant-rat-1 (5): L4 -> I5
      giant-rat-2 (6): L5 -> J5
      giant-rat-3 (7): L6 -> I7

- #15 `roll_action` {"actions": [{"kind": "attack", "actor": "giant-rat-3", "target": "brannoc", "distance": 5, "reason": "The third rat snaps at Brannoc's ankles; a hit bites him, a miss leaves it chewing his boot."}]}
      Giant Rat 3 against Brannoc: Bite, 1+5 = 6 against AC 16: miss.

- #16 `fight` {"action": "next"} (The rats have had their turn.)
      Round 1.
      - 21 Giant Rat 1 (giant-rat-1): HP 7/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 7/7, AC 13
      > 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 12/12, AC 16
      It is the turn of Mittens. Resolve this turn only, then call next.

**DM:**

> Great plans, all three! In a fight, everyone takes turns, and the dice decide who's fastest. The rats are very quick, so they go first. Then it's Mittens, Tilly, Fenn and Brannoc.
> 
> 🐀 Two rats leap onto the children's table. *Splat!* One lands face first in a cream cake. They gobble up everything, getting closer and closer to the children's toes.
> 
> 🐀 The third rat runs at **Brannoc** and tries to bite his ankle, but it only gets a mouthful of boot. Now it's stuck there, chewing and looking confused.
> 
> **Mia, Mittens is next!** Her fur is all puffed up and her white feet are ready to run. She can't hurt the rats, but she can help in other ways. She could:
> - **distract a rat**, so it's easier for a friend to hit
> - **run past the table** and try to get the rats to chase her
> - **sneak over to the fallen tent** to see where the rats came from
> 
> Or she can do something else you think of. What does Mittens do?
> 
> (Tilly's hot buns come right after that, then your fire, then Brannoc's sword!)

*Mia privately (fun 4):* I want to know where the rats came from, but I'm a bit worried something bigger is in that tent with my cat.

*Leo privately (fun 3):* A rat is chewing my boot and I have to wait for the cat and the buns and the fire before I get a go.

*Dana privately (fun 3):* It's Mia's go with the cat, so I can get back to the pan for a minute.

### Round 1.4

Mia: mittens look in the tent. but dont get hurt mittens
Leo: can i kick it off

- #17 `edit_map` {"map": "fair-live", "changes": [{"op": "reveal", "source": "honey-fair/fair", "from": "T1", "to": "T10"}, {"op": "place", "page": "fenns-cat", "at": "R4"}]} (Mittens dashes 80 feet at most, wide around the rats, into the tent and sees the hole at the back.)
      Saved fair-live.
          ABCDEFGHIJKLMNOPQRST
        1 ....................
        2 .ooo......T....#####
        3 .ooo4..........#...#
        4 ...............+.3.=
        5 ......oo56.....#...#
        6 ......oooo.....#####
        7 ....2...7...........
        8 ..T....1...o........
        9 ...........o....o.o.
       10 ....................
      
      Objects:
      1 = brannoc at H8
      2 = fenn at E7
      3 = fenns-cat at R4
      4 = tilly at E3
      5 = giant-rat-1 at I5
      6 = giant-rat-2 at J5
      7 = giant-rat-3 at I7
      
      Terrain: # wall; . floor; + closed door; T tree or pillar, blocks movement and sight; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5  …

- #18 `fight` {"action": "next"} (Mittens has used her turn to dash into the tent.)
      Round 1.
      - 21 Giant Rat 1 (giant-rat-1): HP 7/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 7/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      > 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 12/12, AC 16
      It is the turn of Tilly. Resolve this turn only, then call next.

- #19 `roll` {"rolls": [{"dice": "1d20+3", "target": 13, "reason": "Tilly throws hot buns (improvised, no proficiency) at rat 1 on the table. Hit: damage and the rat yelps. Miss: the buns land on the table and the rats eat them."}, {"dice": "1d4+3", "reason": "Fire damage to rat 1, only if the buns hit."}]}
      1. 1d20+3 = 8 (dice: 5). Failure against 13.
      2. 1d4+3 = 5 (dice: 2).

- #20 `fight` {"action": "next"} (Tilly has thrown the buns and missed.)
      Round 1.
      - 21 Giant Rat 1 (giant-rat-1): HP 7/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 7/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      > 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 12/12, AC 16
      It is the turn of Fenn. Resolve this turn only, then call next.

- #21 `write_page` {"page": "campaign", "append": "**Rat fight, round 1:** Mittens is inside the fallen tent and has found the comb gone, honey drips and the hole at the back. Tilly's hot buns missed; the two rats on the table are eating them. Leo wants to kick the rat off Brannoc's boot."} (Keep track of what the players know.)
      Changed campaign.

**DM:**

> 🐾 **Mittens** runs all the way around the rats, and not one of them sees her. She wriggles under the fallen tent, safe and sound. Then **Fenn** hears her in their thoughts: *"The big honeycomb is GONE. There are sticky honey drips on the grass. They go to a hole in the ground, right at the back. It's dark down there."*
> 
> 🥐 **Tilly** grabs the tray and lets the hot buns fly! They sail over the rats' heads, bounce across the table and roll everywhere. No hits, but the two rats on the table are delighted. More food! They start munching buns, right next to the children's feet.
> 
> **Leo**, yes, you can kick it! Your turn comes right after Mia's. You can pick:
> - **kick it**, to send it flying away from you
> - **swing your sword**, which hurts it a lot more
> 
> **Mia, it's Fenn's turn now!** Your fingers are already crackling with fire. Which rat do you zap?
> - one of the **two rats on the table**, close to the children
> - the **rat chewing on Brannoc's boot**
> 
> Your fire only hits the one you aim at. If you miss, though, a spark could land on something, and the table has a paper tablecloth.

*Mia privately (fun 5):* The kids' toes are about to get bitten so I want that rat zapped, and I skipped the bit about the tablecloth.

*Leo privately (fun 4):* I get to use the sword next, kicking is boring compared to that.

*Dana privately (fun 3):* My buns just fed the rats, which is a bit funny, but now it's the kids' turns and dinner needs me.

### Round 1.5

Mia: the table one!! by the kids
Leo: sword!!

- #22 `roll_action` {"actions": [{"kind": "spell", "actor": "fenn", "spell": "guide:fire-bolt", "target": "giant-rat-1", "reason": "Fenn's fire at a rat on the table. Hit: it burns the rat. Miss: a spark sets the paper tablecloth smouldering."}]}
      Fenn against Giant Rat 1: spell attack, 10+5 = 15 against AC 15: hit. Damage: 7 (7 fire from 1d10: 7). giant-rat-1 hp: 7 -> 0, saved. [cover adds 2 to AC; not counted: the spell's range, higher slots and other effects; half cover from obstacle at G6, obstacle at H6; pass cover: none if it does not count]

- #23 `edit_map` {"map": "fair-live", "changes": [{"op": "remove", "page": "giant-rat-1"}]} (The first rat is out of the fight.)
      Saved fair-live.
      giant-rat-1 removed

- #24 `fight` {"action": "next"} (Fenn's turn is over and Leo has chosen the sword.)
      Round 1.
      - 21 Giant Rat 1 (giant-rat-1): HP 0/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 7/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      > 7 Brannoc (brannoc): HP 12/12, AC 16
      It is the turn of Brannoc. Resolve this turn only, then call next.

- #25 `roll_action` {"actions": [{"kind": "attack", "actor": "brannoc", "attack": "Greatsword", "target": "giant-rat-3", "reason": "Brannoc swings at the rat on his boot. Hit: full damage. Miss: Graze still deals 3."}]}
      Brannoc against Giant Rat 3: Greatsword, 5+5 = 10 against AC 13: miss.

**DM:**

> 🔥 **FWOOSH, Mia!** Fenn's fire shoots over the table and hits the rat smack in the middle. It tumbles off into the grass in a puff of smoke, and it's out of the fight! **One down, two to go.** The children cheer, "The wizard got it!" Not a single toe is singed.
> 
> ⚔️ **Leo**, Brannoc pulls out his enormous sword. The rat looks up with its mouth full of boot. You swing...
> 
> ...and the dice say it's a **miss**. The rat wriggles sideways at the last moment!
> 
> But Brannoc has two special tricks:
> - **His sword is so big that even a miss hurts.** The rat gets a nasty scratch whatever happens.
> - **Once a day, he can roll again.** If the new roll hits, that rat is in *big* trouble. But then the trick is used up until tomorrow.
> 
> **Leo, do you want to roll again now, or save it for later?**

*Mia privately (fun 5):* I zapped a whole rat and the kids cheered for me, which is way more exciting than Leo deciding about his roll.

*Leo privately (fun 4):* I missed, no way, I'm not saving it when the rat is right there on my foot.

*Dana privately (fun 4):* Mia got the rat by the kids and she'll be thrilled, so that was a nice moment even with a lot of reading.

### Round 1.6

Mia: i got one!!!
Leo: again!!
Dana: yay mia

- #26 `update_stats` {"page": "brannoc", "set": {"resources.heroic_inspiration": 0}} (Leo spends Heroic Inspiration on a re-roll.)
      Brannoc: resources.heroic_inspiration: 1 -> 0

- #27 `roll_action` {"actions": [{"kind": "attack", "actor": "brannoc", "attack": "Greatsword", "target": "giant-rat-3", "reason": "Heroic Inspiration re-roll of Brannoc's swing; this result counts. Hit: full damage. Miss: Graze deals 3."}]}
      Brannoc against Giant Rat 3: Greatsword, 3+5 = 8 against AC 13: miss.

- #28 `update_stats` {"page": "giant-rat-3", "add": {"hp": -3}} (Graze: a greatsword miss still deals 3 damage.)
      Giant Rat 3: hp: 7 -> 4

- #29 `fight` {"action": "next"} (Brannoc's turn is over.)
      Round 2.
      > 21 Giant Rat 1 (giant-rat-1): HP 0/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 4/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 12/12, AC 16
      It is the turn of Giant Rat 1, Giant Rat 2, Giant Rat 3. Resolve this turn only, then call next.

- #30 `roll_action` {"actions": [{"kind": "attack", "actor": "giant-rat-3", "target": "brannoc", "reason": "The scratched rat bites Brannoc back; a miss means his armor stops it. The other rat spends its turn finishing the buns."}]}
      Giant Rat 3 against Brannoc: Bite, 19+5 = 24 against AC 16: hit. Damage: 5 (5 piercing from 1d4+3: 2). brannoc hp: 12 -> 7, saved.

- #31 `fight` {"action": "next"} (The rats are done; Mittens is next.)
      Round 2.
      - 21 Giant Rat 1 (giant-rat-1): HP 0/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 4/7, AC 13
      > 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 7/12, AC 16
      It is the turn of Mittens. Resolve this turn only, then call next.

**DM:**

> Yes, Mia, you did! 🎉
> 
> ⚔️ **Leo**, Brannoc swings again with all his might... and the rat ducks! **Another miss.** But the huge blade still scratches it, and it's hurt now. It squeaks furiously...
> 
> 🐀 ...and **bites Brannoc** right above the boot. Ouch! That's 5 points of damage, so you have **7 of your 12 health points** left. Don't worry, Brannoc has had worse. On your next turn, you can catch your breath to heal a bit **and** swing your sword as well.
> 
> 🐀 The rat on the table swallows the last bun and burps. No more cakes. It sniffs... and looks at a little boy's bare toes. "Go away!" he squeaks. **It's going to bite him next!**
> 
> It's your turn again, heroes!
> 
> - **Mia**, what does **Mittens** do? She's safe in the tent, next to the dark hole. She can peek inside, or run back and distract a rat to help a friend.
> - **Dana**, what does **Tilly** do? You're a short run from the table, with a sword and a bow. You hit extra hard when a rat is distracted or a friend is right next to it.
> 
> After that it's Fenn's turn, then Brannoc's.

*Mia privately (fun 4):* The dark hole is creepy so I'd rather Mittens came out of there, and the little boy needs help.

*Leo privately (fun 2):* My huge sword keeps missing and the rat bit me, while Mia already got a kill.

*Dana privately (fun 4):* A rat going for a little boy's toes actually got me, so I want it gone right now.

### Round 1.7

Mia: mittens come back and save the boy
Leo: 2 misses?? thats so dumb
Dana: shoot it!! leave that boy

- #32 `edit_map` {"map": "fair-live", "changes": [{"op": "place", "page": "fenns-cat", "at": "K4"}]} (Mittens runs back 35 feet and distracts the rat on the table, using the Help action.)
      Saved fair-live.
      fenns-cat (3): R4 -> K4

- #33 `fight` {"action": "next"} (Mittens has moved and used Help; Tilly is next.)
      Round 2.
      - 21 Giant Rat 1 (giant-rat-1): HP 0/7, AC 13; Giant Rat 2 (giant-rat-2): HP 7/7, AC 13; Giant Rat 3 (giant-rat-3): HP 4/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      > 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 7/12, AC 16
      It is the turn of Tilly. Resolve this turn only, then call next.

- #34 `roll_action` {"actions": [{"kind": "attack", "actor": "tilly", "attack": "Shortbow", "target": "giant-rat-2", "advantage": "advantage", "reason": "Tilly shoots the rat on the table while Mittens distracts it. Hit: damage with Sneak Attack. Miss: the arrow sticks in the table and the rat goes for the boy next."}]}
      Tilly against Giant Rat 2: Shortbow, 11+5 (advantage, dropped 4) = 16 against AC 15: hit. Damage: 6 (5 piercing from 1d6+3: 2; 1 piercing from 1d6: 1). giant-rat-2 hp: 7 -> 1, saved. [cover adds 2 to AC; advantage: the DM's call; half cover from obstacle at I5; pass cover: none if it does not count]

- #35 `fight` {"action": "next"} (Tilly has shot; Fenn is next.)
      Round 2.
      - 21 Giant Rat 1 (giant-rat-1): HP 0/7, AC 13; Giant Rat 2 (giant-rat-2): HP 1/7, AC 13; Giant Rat 3 (giant-rat-3): HP 4/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      > 8 Fenn (fenn): HP 8/8, AC 12
      - 7 Brannoc (brannoc): HP 7/12, AC 16
      It is the turn of Fenn. Resolve this turn only, then call next.

- #36 `read_page` {"pages": ["guide:magic-missile"]} (Check it before offering it to Mia.)
      # Magic Missile (spell)
      Page: guide:magic-missile
      Summary: Level 1 evocation spell. You create three glowing darts of magical force. Each dart strikes a creature of your choice that you can see within range.
      
      Level 1 Evocation (Sorcerer, Wizard)
      Casting Time: Action
      Range: 120 feet
      Components: V, S
      Duration: Instantaneous
      
      You create three glowing darts of magical force. Each dart strikes a creature of your choice that you can see within range. A dart deals 1d4 + 1 Force damage to its target. The darts all strike simultaneously, and you can direct them to hit one creature or several.
      **Using a …

**DM:**

> Ugh, Leo, it really is rotten luck. Those were two horrible rolls. But both of your misses still count for something: that rat is limping now, and your turn is coming right up.
> 
> 🐾 **Mittens** shoots out of the tent and skids to a stop by the table. *HSSSSS!* The rat spins around to stare at her and forgets all about the boy.
> 
> 🏹 That's just what **Tilly** needs. *Twang!* The arrow flies past the cakes and **hits the rat!** It squeals and wobbles about, and it can barely stand. The boy pulls up his feet and whispers, "Good kitty."
> 
> Both rats are hurt now, but neither has given up.
> 
> **Mia, it's Fenn's turn!** You could:
> - **throw fire again** at one rat. You might miss, but you can do it as often as you like.
> - **cast Magic Missile:** three glowing darts that **never miss**! You can send them all at one rat or share them out. Fenn only has enough magic for two big spells like this today.
> 
> Which one, and which rat? The one on the table is almost finished, and the other is still fighting Brannoc.
> 
> **Leo**, you're straight after Mia, so get ready! Will Brannoc swing his sword, kick, or try something else? And do you want to catch your breath and heal a bit too?

*Mia privately (fun 5):* Darts that never miss sound amazing, and Mittens saved the boy so she's the best cat ever.

*Leo privately (fun 3):* It's nearly my turn and this rat is going to get it this time, I hope the dice stop being dumb.

*Dana privately (fun 4):* I actually hit it and saved the boy with the cat's help, which felt great.

### Round 1.8

Mia: magic darts!! one on each
Leo: sword. n heal
Dana: good kitty 😂

- #37 `roll` {"rolls": [{"dice": "2d4+2", "reason": "Two of Fenn's magic darts at the rat on the table (rat 2, 1 hp left)."}, {"dice": "1d4+1", "reason": "One of Fenn's magic darts at Brannoc's rat (rat 3, 4 hp left)."}]}
      1. 2d4+2 = 7 (dice: 3, 2).
      2. 1d4+1 = 3 (dice: 2).

- #38 `update_stats` {"page": "fenn", "add": {"resources.slots_1": -1}} (Magic Missile uses a spell slot.)
      Fenn: resources.slots_1: 2 -> 1

- #39 `update_stats` {"page": "giant-rat-2", "set": {"hp": 0}} (Two magic darts finish the rat on the table.)
      Giant Rat 2: hp: 1 -> 0

- #40 `update_stats` {"page": "giant-rat-3", "add": {"hp": -3}} (One magic dart hits Brannoc's rat.)
      Giant Rat 3: hp: 4 -> 1

- #41 `edit_map` {"map": "fair-live", "changes": [{"op": "remove", "page": "giant-rat-2"}]} (The table rat is out of the fight.)
      Saved fair-live.
      giant-rat-2 removed

- #42 `fight` {"action": "next"} (Fenn is done; Brannoc is next.)
      Round 2.
      - 21 Giant Rat 1 (giant-rat-1): HP 0/7, AC 13; Giant Rat 2 (giant-rat-2): HP 0/7, AC 13; Giant Rat 3 (giant-rat-3): HP 1/7, AC 13
      - 20 Mittens (fenns-cat): HP 2/2, AC 12
      - 9 Tilly (tilly): HP 10/10, AC 14
      - 8 Fenn (fenn): HP 8/8, AC 12
      > 7 Brannoc (brannoc): HP 7/12, AC 16
      It is the turn of Brannoc. Resolve this turn only, then call next.

- #43 `roll_action` {"actions": [{"kind": "attack", "actor": "brannoc", "attack": "Greatsword", "target": "giant-rat-3", "reason": "Brannoc swings at the limping rat. Hit: full damage. Miss: Graze deals 3, which is still enough."}]}
      Brannoc against Giant Rat 3: Greatsword, 18+5 = 23 against AC 13: hit. Damage: 7 (7 slashing from 2d6+3: 2, 2). giant-rat-3 hp: 1 -> 0, saved.

- #44 `roll` {"rolls": [{"dice": "1d10+1", "reason": "Brannoc's Second Wind: hit points regained, up to his maximum of 12."}]}
      1d10+1 = 10 (dice: 9).

- #45 `update_stats` {"page": "brannoc", "set": {"hp": 12, "resources.second_wind": 1}} (Second Wind heals Brannoc to full.)
      Brannoc: hp: 7 -> 12; resources.second_wind: 2 -> 1

- #46 `fight` {"action": "end", "who": ["giant-rat-1", "giant-rat-2", "giant-rat-3"]} (All three rats are beaten.)
      The fight is over after 2 rounds. Removed: giant-rat-1, giant-rat-2, giant-rat-3.
      Still in the notes:
      - Mittens (fenns-cat): HP 2/2, AC 12
      - Tilly (tilly): HP 10/10, AC 14
      - Fenn (fenn): HP 8/8, AC 12
      - Brannoc (brannoc): HP 12/12, AC 16
      If it applies: write what became of the creatures that remain; move those who leave the map fair-live.

- #47 `write_page` {"page": "campaign", "append": "**Rat fight won in round 2:** Fenn's fire and magic darts beat two rats, Brannoc's sword the third. Mittens and Tilly saved a barefoot boy. No child was hurt. Brannoc is at full health; Fenn has 1 spell slot left. Next: Brindle asks for help and offers 20 gold pieces, and Corvin offers to call off the contest. The rats' fur smells of cherry pipe smoke, to be told if someone looks closely."} (Record the outcome and what comes next.)
      Changed campaign.

**DM:**

> ✨ **Mia**, three glowing darts whizz out of Fenn's fingers. I sent the extra one to the table to keep the boy safe. *Zip, zip!* The rat on the table topples over, right into the last cream cake. *Zip!* The third dart hits Brannoc's rat, and it staggers...
> 
> ⚔️ **...and LEO, THAT'S A HIT!** A huge one! Brannoc's sword comes whistling down, and the last rat is finished. Then he takes a deep breath, rolls his shoulders and feels as good as new. **You're back to full health: 12 out of 12!**
> 
> **🎉 You won!** Not one child was hurt. The whole meadow cheers, the fiddler plays a victory tune, and the barefoot boy gives Mittens the biggest hug of her life.
> 
> Then you hear someone crying. A round, sunburnt woman in a beekeeper's hat is standing by the fallen tent.
> 
> "My honeycomb! My beautiful prize honeycomb! It's gone!" This is **Brindle**, the beekeeper. "I needed that prize money to mend my roof. Please, brave heroes, will you find it? I'll give you 20 gold pieces, and all the honey you can carry!"
> 
> A thin, very neat man with a pipe pats her on the shoulder. "What a shame, Brindle," he says. "What a shame. I'm **Corvin**, I keep bees too. Perhaps we should just call off the contest. No need to send these good people down some nasty hole."
> 
> Only Fenn and Mittens know what's in the tent so far: the sticky honey drips, and the dark hole they lead to.
> 
> **What do you do?** You could talk to Brindle or Corvin, look at the rats, explore the hole, or try something else entirely.

*Mia privately (fun 5):* We won and the honey is down the hole, which I want to tell the bee lady even though going in the dark is a bit scary, and I didn't think about the pipe man being sneaky.

*Leo privately (fun 5):* That hit was awesome and now I want to see if there's something bigger to fight down the hole.

*Dana privately (fun 4):* That Corvin is obviously up to something, and now I quite want to know what.

### Round 1.9

Mia: theres a hole in the tent!! mittens saw honey goin in it
Leo: YESSS got him. go in the hole
Dana: pipe man is dodgy

- #48 `view_map` {"map": "honey-fair/tunnels"} (The heroes are about to go into the hole.)
          ABCDEFGHIJKLMNOPQRST
        1 ####################
        2 #=...####.oo.o#####
        3 ####...##.....#####
        4 ####...........####
        5 #####.####+########
        6 #####.###........##
        7 #~~##....,,,.....##
        8 #~~~+.###,,,..oo.##
        9 #~~##.###........##
       10 ####################
      
      Labels:
      B2: up to the meadow
      F4: string and bucket of bees
      L2: the kobolds' store
      K7: warm sand, Ember's bed
      C8: stream, the back door
      
      Terrain: # wall; . floor; + closed door; ~ water, difficult; , difficult ground; o furniture or low obstacle, difficult; = bridge or stairs; blank unexplored. One square is 5 feet.

- #49 `write_page` {"page": "honey-fair/corvin", "append": "**In play:** he mentioned a \"nasty hole\" before anyone had told the fair about it. Brindle had not known of any hole. Dana (Tilly) already finds him dodgy."} (His slip is a clue the players may use later.)
      Changed honey-fair/corvin.

**DM:**

> "A hole?" says Brindle, and she stops crying. "**What** hole? There was no hole in my tent this morning!"
> 
> Corvin coughs on his pipe. "Oh, well... one just supposes. Rats. Holes. You know." He smiles a very neat smile.
> 
> **Dana**, Tilly has met a lot of tricky people, and she notices something. Corvin said "nasty hole" *before* Mia told anyone about it.
> 
> Meanwhile, **Leo**, Brannoc heaves up the heavy canvas, and there it is, just as Mittens said. The honey drips lead over the edge and down into the dark. Warm air drifts out, and it smells of honey.
> 
> All around the hole there are **little footprints with three toes**. Those aren't rat feet. Something else has been here, and it walks on two legs!
> 
> The tunnel is low. Tilly can walk straight in, but Brannoc and Fenn will have to stoop. **Mia**, Fenn and Mittens can both see in the dark. The others can't, so they'll need a light.
> 
> - **Dana**, do you want to ask Corvin a question or have a sneaky look around first, or go straight down?
> - **Leo and Mia**, who goes first into the tunnel? And do you creep in quietly or charge in?

*Mia privately (fun 4):* The dark hole with weird three-toe feet is scary, so Brannoc can definitely go in front.

*Leo privately (fun 5):* Three toe footprints has got to be some kind of dragon and I want to be first to fight it.

*Dana privately (fun 5):* I got a real clue of my own and I'm enjoying catching him out.

### Round 1.10

Mia: leo goes first hes got the big sword. im not scared
Leo: me first!! charge. is it a baby dragon
Dana: oi pipe man how did u know theres a hole??

- #50 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "insight", "ability": "wis", "dc": 12, "reason": "Tilly watches Corvin as he answers. Success: she sees him glance nervously at the blanket in his cart. Failure: his answer is smooth and she only knows he is dodging."}, {"kind": "check", "actor": "brannoc", "skill": "perception", "dc": 12, "advantage": "disadvantage", "reason": "Brannoc charges down the dim tunnel. Success: he sees the string at shin height in time. Failure: he runs into it and the bucket of bees tips."}]}
      1. Tilly: insight, 9+1 = 10 against DC 12: failure. [no insight bonus in the stats, so plain wis was used]
      2. Brannoc: perception, 6+3 (disadvantage, dropped 15) = 9 against DC 12: failure. [disadvantage: the DM's call]

- #51 `roll_action` {"actions": [{"kind": "save", "actor": "brannoc", "ability": "dex", "dc": 12, "reason": "Brannoc trips the string. Success: he jumps clear of the bucket of bees. Failure: 1d4 poison damage from stings and a lot of noise."}]}
      Brannoc: dex save, 14+1 = 15 against DC 12: success.

- #52 `roll` {"rolls": [{"dice": "1d4", "reason": "Bee sting damage to Brannoc, only if he fails the save."}]}
      1d4 = 2 (dice: 2).

- #53 `edit_map` {"map": "tunnels-live", "title": "Under the Meadow, live", "summary": "Live map of the tunnels as far as the heroes have seen them.", "changes": [{"op": "new", "width": 20, "height": 10}, {"op": "reveal", "source": "honey-fair/tunnels", "from": "A1", "to": "H5"}, {"op": "place", "page": "brannoc", "at": "F4"}, {"op": "place", "page": "fenn", "at": "D2"}, {"op": "place", "page": "fenns-cat", "at": "C2"}]} (Brannoc and Fenn are in the tunnel.)
      Saved tunnels-live.
          ABCDEFGHIJKLMNOPQRST
        1 ########
        2 #=32.###
        3 ####...#
        4 ####.1..
        5 #####.##
        6 
        7 
        8 
        9 
       10 
      
      Objects:
      1 = brannoc at F4
      2 = fenn at D2
      3 = fenns-cat at C2
      
      Terrain: # wall; . floor; = bridge or stairs; blank unexplored. One square is 5 feet.

- #54 `edit_map` {"map": "tunnels-live", "changes": [{"op": "place", "page": "brannoc", "at": "G4"}, {"op": "label", "at": "F4", "text": "cross bees, tipped bucket"}]} (Brannoc jumped clear; the bees are now between him and Fenn.)
      Saved tunnels-live.
          ABCDEFGHIJKLMNOPQRST
        1 ########
        2 #=32.###
        3 ####...#
        4 ####..1.
        5 #####.##
        6 
        7 
        8 
        9 
       10 
      
      Objects:
      1 = brannoc at G4
      2 = fenn at D2
      3 = fenns-cat at C2
      
      Labels:
      F4: cross bees, tipped bucket
      
      Terrain: # wall; . floor; = bridge or stairs; blank unexplored. One square is 5 feet.

- #55 `write_page` {"page": "campaign", "append": "**In the tunnels:** Brannoc (with a torch) charged in, tripped the bee bucket at F4 and jumped clear to G4, unhurt. Fenn and Mittens are behind the bees at D2. Tilly is still in the tent with Corvin, who claimed he heard the ground give way. The kobolds have heard the noise. Map: [[tunnels-live]]. Leo guessed there is a baby dragon; neither confirmed nor denied."} (Keep track of where everyone is.)
      Changed campaign.

**DM:**

> A baby dragon, Leo? Ooh, wouldn't you like to know! There's one way to find out...
> 
> 🎪 **Up in the tent**, Corvin turns a bit pink. "How did I know? I, er, heard the ground give way. Good ears, you see. What a shame about the honeycomb." **Dana**, Tilly can't quite tell what he's hiding, but that wasn't a proper answer.
> 
> 🔦 **Down in the hole**, Brannoc lights a torch and **CHARGES!** Fenn and Mittens hurry after him. Around the corner, Brannoc's boot catches on something. *Twang!* It's a string! A bucket tips over above his head, and it's full of...
> 
> **🐝 BEES! Very cross bees!**
> 
> Brannoc dives forward and rolls clear. **Not a single sting!** Great jump, Leo.
> 
> But now a buzzing cloud of bees fills the tunnel, with Brannoc on one side and Fenn and Mittens on the other. Somebody *made* that trap, out of string and an old bucket.
> 
> From the dark ahead of Brannoc comes a tiny, squeaky whisper: *"Big one! Big one got past the bees! What do we do?"* Then there's the patter of little feet.
> 
> - **Mia**, how do Fenn and Mittens get past the bees? Fenn knows lots of small magic tricks, like making sounds and pictures, or moving things with a ghostly hand.
> - **Leo**, Brannoc can hear them whispering. What does he do or say?
> - **Dana**, does Tilly keep after Corvin, have a sneaky look around the fair, or follow the others down?

*Mia privately (fun 4):* Bees are scary and I don't want to hurt them or get stung, and Fenn has a sleep spell so that should work.

*Leo privately (fun 5):* The bees were cool and something down there is scared of me, so obviously I'm going after it.

*Dana privately (fun 5):* He went pink and dodged the question, so I really want to snoop on him while the kids deal with the bees.

### Round 1.11

Mia: can i make the bees go to sleep
Leo: chase them!!
Dana: i sneak a look at his stuff

- #56 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "stealth", "dc": 12, "reason": "Tilly searches Corvin's cart. Success: she finds the rat cage and nobody notices. Failure: she finds it, but Corvin catches her there."}, {"kind": "check", "actor": "brannoc", "skill": "athletics", "dc": 12, "reason": "Brannoc chases the small creatures, stooping. Success: he catches up with one before the door. Failure: the door slams and is barred in front of him."}]}
      1. Tilly: stealth, 9+7 = 16 against DC 12: success.
      2. Brannoc: athletics, 17+5 = 22 against DC 12: success.

- #57 `read_page` {"pages": ["guide:sleep", "guide:kobold-warrior"]} (Check Mia's sleep idea and what Brannoc is chasing.)
      # Sleep (spell)
      Page: guide:sleep
      Summary: Level 1 enchantment spell. Each creature of your choice in a 5-foot-radius Sphere centered on a point within range must succeed on a Wisdom saving throw or have the Incapacitated condition until the end of its next turn, at which point it must repeat the save.
      
      Level 1 Enchantment (Bard, Sorcerer, Wizard)
      Casting Time: Action
      Range: 60 feet
      Components: V, S, M (a pinch of sand or rose petals)
      Duration: Concentration, up to 1 minute
      
      Each creature of your choice in a 5-foot-radius Sphere centered on a point within range must succeed on a Wisdom saving  …

- #58 `edit_map` {"map": "tunnels-live", "changes": [{"op": "reveal", "source": "honey-fair/tunnels", "from": "I3", "to": "P5"}, {"op": "place", "page": "brannoc", "at": "J4"}]} (Brannoc has chased the creatures as far as a closed door.)
      Saved tunnels-live.
          ABCDEFGHIJKLMNOPQRST
        1 ########
        2 #=32.###
        3 ####...##.....##
        4 ####.....1.....#
        5 #####.####+#####
        6 
        7 
        8 
        9 
       10 
      
      Objects:
      1 = brannoc at J4
      2 = fenn at D2
      3 = fenns-cat at C2
      
      Labels:
      F4: cross bees, tipped bucket
      
      Terrain: # wall; . floor; + closed door; = bridge or stairs; blank unexplored. One square is 5 feet.

- #59 `write_page` {"title": "Button", "type": "npc", "summary": "A small, frightened kobold whom Brannoc caught by the door in the tunnels. Blurts out secrets.", "text": "Wears a big brass button on a string and has not told anyone its name yet. One of [[honey-fair/tikka]]'s nine kobolds; stats as [[guide:kobold-warrior]]. Unarmed and terrified. Has let slip that the honey is needed for \"her\", without saying who. The other two or three ran through the door at K5 on [[tunnels-live]]."} (Leo caught a kobold who may matter later.)
      Created button.

- #60 `write_page` {"page": "honey-fair/corvin", "append": "**In play:** Tilly searched his cart unseen and found the empty rat cage under the blanket, with grey fur and the smell of cherry pipe smoke. He does not know. The collector's letter is still in his coat."} (Tilly found the first real evidence.)
      Changed honey-fair/corvin.

**DM:**

> 🏃 **Leo**, Brannoc thunders down the tunnel, bent almost double. Three little shapes scurry ahead of him. Two dash through a wooden door and slam it, but **you catch the third one by its tail!**
> 
> It's a **kobold**, a little lizard person no bigger than Tilly, with a big brass button on a string around its neck. It has no weapon, and it's shaking all over.
> 
> "Don't squash me, big one! We're not bad! We only took the honey because she needs it, she's so..." It slaps both hands over its mouth. "Oops."
> 
> 🎪 **Dana**, Tilly slips away while Corvin fusses with his pipe. He has a cart nearby, with a lumpy blanket in the back. You lift one corner and find **a big, empty cage!** There are tufts of grey rat fur in it, and it smells of cherry pipe smoke. Nobody saw you.
> 
> 🐝 **Mia**, yes, you can! What a clever idea. You have two ways to do it:
> - **Cast Sleep.** It's strong magic, and it could make the whole cloud nod off. But it's Fenn's last big spell until you have a rest.
> - **Make puffs of smoke** with a small magic trick. Beekeepers use smoke to make bees calm and dozy. It's free, but it's a bit trickier, and Fenn has to creep past them.
> 
> **What now?**
> - **Mia**, Sleep or smoke?
> - **Leo**, what do you say to the little kobold? Or what do you do with it?
> - **Dana**, do you show everyone the cage, have a word with Corvin, or keep it secret and hurry down to the others?

*Mia privately (fun 5):* The lizard guy is basically an animal and I want to pet him, so I forgot all about picking sleep or smoke.

*Leo privately (fun 5):* She has to be a dragon, and if it is I really really want to see it and probably fight it.

*Dana privately (fun 5):* Finding the cage was brilliant, I worked it out and I'm properly hooked now, even if tea is getting late.

### Round 1.12

Mia: dont squash him leo!! hes little
Leo: whos she?? is it a dragon
Dana: HE brought the rats!! i show everyone the cage

- #61 `write_page` {"page": "honey-fair/corvin", "append": "**In play:** Tilly showed the whole fair the rat cage. Brindle and the villagers believe her. Corvin blurted out that something worth more than honey is hidden below, then ran towards the stream, where his hired hands wait by the back door of the tunnels. Whether Tilly stops him is Dana's next choice."} (Corvin's scheme has been exposed.)
      Changed honey-fair/corvin.

- #62 `write_page` {"page": "button", "append": "Told Brannoc its name and gave away that there is a small, sick dragon behind the door. Mia (Fenn) asked Leo not to squash it, and it has noticed the kindness."} (The heroes now know about the dragon.)
      Changed button.

**DM:**

> 🐉 Fenn's voice echoes down the tunnel, past the bees: *"Don't squash him! He's little!"* The kobold's ears prick up. It looks a tiny bit less scared.
> 
> But at **Leo's** question, its eyes go as round as plates.
> 
> "D-d-dragon? What dragon? There's no dragon! **Who told you about the dragon?!**" It thinks about that. "...Oh, *bother*."
> 
> Its shoulders droop. "I'm Button. She's only a baby, big one. She's no bigger than a cat, and she's poorly. She coughs and coughs. Honey is the only thing that helps." Button points a shaky claw at the wooden door. "She's through there. Please don't hurt her."
> 
> **You guessed it, Leo! It IS a baby dragon!**
> 
> 🎪 **Up at the fair**, Tilly holds the cage up high for everyone to see. The fiddler stops playing. "That's rat fur!" somebody shouts. "It stinks of his pipe!" shouts somebody else.
> 
> Brindle turns to Corvin. "You wished me luck this morning," she says quietly. "For the first time in nine years."
> 
> Corvin's smile falls right off. "Oh, keep your silly honey! There's something down there worth a hundred honeycombs, and **I'm** going to have it!" He shoves past the cake stall and runs for the stream!
> 
> - **Dana**, Corvin's getting away! What does Tilly do?
> - **Mia**, the bees are still in Fenn's way. Will you use the Sleep spell or puffs of smoke?
> - **Leo**, Button is looking up at you. What does Brannoc say or do?

*Mia privately (fun 5):* A sick baby dragon is the best thing that has ever happened and I need to get past these bees right now.

*Leo privately (fun 5):* A real baby dragon and I called it, I don't even want to fight it, I want to hold it and maybe keep it.

*Dana privately (fun 5):* I'm completely into this now, that sneaky man is not getting to the baby dragon.

### Round 1.13

Mia: A BABY DRAGON!!! smoke the bees i wanna pet her
Leo: i KNEW it. can i pet it
Dana: NO you dont. i trip him!!

- #63 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "skill": "acrobatics", "dc": 12, "reason": "Tilly trips the running Corvin. Success: he falls flat in front of everyone and the letter drops out of his coat. Failure: he stumbles on and reaches his hired hands by the stream."}, {"kind": "check", "actor": "fenn", "skill": "arcana", "dc": 10, "reason": "Fenn calms the bees with puffs of magical smoke. Success: the bees doze off and Fenn and Mittens stroll past. Failure: they get past, but Fenn is stung for 1 damage."}]}
      1. Tilly: acrobatics, 11+5 = 16 against DC 12: success.
      2. Fenn: arcana, 10+5 = 15 against DC 10: success.

- #64 `edit_map` {"map": "tunnels-live", "changes": [{"op": "reveal", "source": "honey-fair/tunnels", "from": "J6", "to": "R9"}, {"op": "fill", "from": "K5", "to": "K5", "terrain": "/"}, {"op": "place", "page": "brannoc", "at": "K6"}, {"op": "place", "page": "fenn", "at": "L6"}, {"op": "place", "page": "fenns-cat", "at": "M6"}, {"op": "place", "page": "button", "at": "J6"}, {"op": "place", "page": "honey-fair/ember", "at": "K8"}, {"op": "place", "page": "honey-fair/tikka", "at": "K7"}]} (Button leads the heroes through the door into the nest.)
      Saved tunnels-live.
          ABCDEFGHIJKLMNOPQRST
        1 ########
        2 #=...###
        3 ####...##.....##
        4 ####...........#
        5 #####.####/#####
        6          4123....#
        7          ,6,.....#
        8          ,5,..oo.#
        9          ........#
       10 
      
      Objects:
      1 = brannoc at K6
      2 = fenn at L6
      3 = fenns-cat at M6
      4 = button at J6
      5 = honey-fair/ember at K8
      6 = honey-fair/tikka at K7
      
      Labels:
      F4: cross bees, tipped bucket
      
      Terrain: # wall; . floor; / open door; , difficult ground; o furniture or low obstacle, difficult; = bridge or stairs; blank unexplored. One square is 5 feet.

- #65 `write_page` {"page": "honey-fair/corvin", "append": "**In play:** Tilly tripped him in front of the whole fair and he gave up. Tilly has the collector's letter: 200 gold pieces for a live dragon hatchling. The villagers hold him. He says that two hired hands are already at the stream with wet straw, to smoke the kobolds out at his whistle or when the fair bell rings for the prize. The bell has not rung yet."} (Corvin is caught, but his plan still threatens the nest.)
      Changed honey-fair/corvin.

- #66 `write_page` {"page": "campaign", "append": "**The nest:** Fenn smoked the bees to sleep. Brannoc, Fenn, Mittens and [[button]] have reached Ember and Tikka, who denied having any honey. Mia and Leo both want to pet Ember; calm and gentle works, a fright makes her sneeze fire. Tilly is at the fair with the caught Corvin and the letter."} (Keep track of where everyone is.)
      Changed campaign.

**DM:**

> 🎪 **Dana**, Tilly sticks out one small foot. *WHUMP!* Corvin flies through the air and lands flat on his face in a cream cake. The whole fair roars with laughter! "All right, all right! I give up!" he groans, and two big farmers sit on him.
> 
> A letter has fallen out of his coat: *"I will pay 200 gold pieces for a baby dragon. **Alive.**"*
> 
> Corvin wipes cream off his nose. "You're too late anyway. My two men are at the stream, by the back door to those tunnels. When the prize bell rings, they'll fill the place with smoke and grab her!"
> 
> Over by the stage, a cheerful old man who hasn't heard a word is **reaching for the bell rope...**
> 
> 💨 **Mia**, *puff, puff, puff!* Little clouds of smoke drift from Fenn's fingers. The bees go *bzzz... bzz... zzz* and settle down for a nap. Fenn and Mittens tiptoe past, and Button opens the door for everyone.
> 
> 🐉 The room is as warm as a bath. In a bed of sand lies a **tiny copper dragon** with enormous eyes. She coughs, and out pops a wobbly smoke ring. Then she sees Mittens, and her tail gives a little wag.
> 
> A fierce kobold with a **thimble for a helmet** jumps in front of her. "Stay back, big ones! I'm Tikka! And we have NO honey!" She's standing in front of a very large honeycomb. "That's... yellow water."
> 
> **Leo and Mia**, yes, you can try to pet her! But she's little and frightened, and scared dragons sneeze *fire*. How do you show her and Tikka that you're friends?
> 
> **Dana**, the old man has his hand on the rope! What does Tilly do?

*Mia privately (fun 5):* This is the best part ever and I really want her to like me and Mittens so she doesn't get scared and sneeze fire.

*Leo privately (fun 5):* This is the best bit, I'd even put my sword down if it means I get to pet her.

*Dana privately (fun 5):* My heart actually jumped at that bell, and I'm having a great time even though the pan has been ignored for ages.

### Round 1.14

Mia: i sit down and be rly quiet and mittens goes to say hi. hello baby 🥺
Leo: i put my sword down. here dragon dragon
Dana: STOP dont ring it!!

- #67 `roll_action` {"actions": [{"kind": "check", "actor": "tilly", "ability": "cha", "dc": 12, "advantage": "advantage", "reason": "Tilly shouts at the hard-of-hearing bell ringer, and the whole crowd joins in, which gives Advantage. Success: he lets go of the rope. Failure: he waves back cheerfully and rings it, and the men at the stream light the straw."}]}
      Tilly: cha check, 9+0 (advantage, dropped 3) = 9 against DC 12: failure. [advantage: the DM's call]

- #68 `edit_map` {"map": "tunnels-live", "changes": [{"op": "place", "page": "honey-fair/ember", "at": "L7"}, {"op": "place", "page": "fenns-cat", "at": "M7"}]} (Ember has crept out to Fenn and Mittens.)
      Saved tunnels-live.
      honey-fair/ember (5): K8 -> L7
      fenns-cat (3): M6 -> M7

- #69 `write_page` {"page": "campaign", "append": "**The bell rang:** the old man did not hear Tilly. Two hired hands (stats of [[guide:bandit]]) have lit wet straw at the stream's back door. Smoke fills the nest in about three rounds, then they come in with a sack. Ember is in Fenn's lap and trusts Fenn, Mittens and Brannoc, who laid his sword on the floor. Tikka trusts them now and has told them that \"pipe man\" told her when the tent would be empty. Ways out: the front tunnel and hole, or the back door. Tilly is at the fair with Brindle."} (Record the ticking clock and who trusts whom.)
      Changed campaign.

**DM:**

> 🐉 **Mia**, Fenn sits down and stays very, very quiet. Mittens pads over on her white feet and touches noses with the baby dragon. *Boop.*
> 
> **Leo**, Brannoc's big sword goes down on the floor. *Clunk.* The dragon looks at it. She looks at you. Then she creeps out of the sand, sniffs Brannoc's hand, and climbs into Fenn's lap. **You can both pet her!** Her scales are as warm as fresh toast, and she makes a rumbly noise, a bit like purring.
> 
> Tikka's thimble slips down over one eye. "She doesn't like *anybody*," she whispers. "Her name is **Ember**. I'm sorry about the honey, big ones. The pipe man told us when the tent would be empty. She was so ill, and I didn't know what else to do."
> 
> 🔔 **Dana**, Tilly yells, "STOP! DON'T RING IT!" Half the fair yells it with you. The old man cups his ear, smiles and waves. "Ring it? Right you are, dear!"
> 
> ***DING! DONG! DING!***
> 
> 💨 Down in the nest, everyone hears the bell. A moment later, **grey smoke** comes curling in from the tunnel on the far left, the one that leads to the stream. Ember starts to cough. Somewhere in the smoke, a gruff voice says, "Get the sack ready."
> 
> "That's our back door!" squeaks Tikka. There's still time before the smoke fills the room, but not much!
> 
> - **Mia**, Ember is hiding her face in Fenn's robe. What do you do?
> - **Leo**, two men are coming, and your sword is by your feet. What does Brannoc do?
> - **Dana**, Tilly could dive down the hole to help, or run to the stream and surprise the men from behind. Brindle has grabbed a bucket of water and says, "I'm coming with you!" Where do you go?

*Mia privately (fun 5):* Nobody is putting my dragon in a sack, and I still have my sleep magic, even if the smoke and the gruff voice are pretty scary.

*Leo privately (fun 5):* Now there's actual bad guys to fight and they want my dragon, so this is the best part so far.

*Dana privately (fun 5):* I want to sneak up behind those two and save that poorly little dragon, and dinner can wait.

### Round 1.15

Mia: i hold ember tight. and i do sleep on the bad guys!!
Leo: get my sword. NOBODY takes ember!!
Dana: stream. come on brindle!!

- #70 `copy_page` {"from": "guide:bandit", "title": "Hired Hand", "count": 2} (Corvin's two men are coming for Ember.)
      Copied guide:bandit to hired-hand-1, hired-hand-2.

- #71 `edit_map` {"map": "tunnels-live", "changes": [{"op": "reveal", "source": "honey-fair/tunnels", "from": "A6", "to": "I10"}, {"op": "place", "page": "tilly", "at": "D8"}]} (Tilly reaches the stream and the back door.)
      Saved tunnels-live.
          ABCDEFGHIJKLMNOPQRST
        1 ########
        2 #=...###
        3 ####...##.....##
        4 ####...........#
        5 #####.####/#####
        6 #####.###412.....#
        7 #~~##....,653....#
        8 #~~7+.###,,,..oo.#
        9 #~~##.###........#
       10 #########
      
      Objects:
      1 = brannoc at K6
      2 = fenn at L6
      3 = fenns-cat at M7
      4 = button at J6
      5 = honey-fair/ember at L7
      6 = honey-fair/tikka at K7
      7 = tilly at D8
      
      Labels:
      F4: cross bees, tipped bucket
      
      Terrain: # wall; . floor; + closed door; / open door; ~ water, difficult; , difficult ground; o furniture or low obstacle, difficult; = bridge or stairs; blank unexplored …

- #72 `edit_map` {"map": "tunnels-live", "changes": [{"op": "fill", "from": "E8", "to": "E8", "terrain": "/"}, {"op": "place", "page": "hired-hand-1", "at": "H7"}, {"op": "place", "page": "hired-hand-2", "at": "G7"}]} (The two men come up the tunnel towards the nest.)
      Saved tunnels-live.
          ABCDEFGHIJKLMNOPQRST
        1 ########
        2 #=...###
        3 ####...##.....##
        4 ####...........#
        5 #####.####/#####
        6 #####.###412.....#
        7 #~~##.98.,653....#
        8 #~~7/.###,,,..oo.#
        9 #~~##.###........#
       10 #########
      
      Objects:
      1 = brannoc at K6
      2 = fenn at L6
      3 = fenns-cat at M7
      4 = button at J6
      5 = honey-fair/ember at L7
      6 = honey-fair/tikka at K7
      7 = tilly at D8
      8 = hired-hand-1 at H7
      9 = hired-hand-2 at G7
      
      Labels:
      F4: cross bees, tipped bucket
      
      Terrain: # wall; . floor; / open door; ~ water, difficult; , difficult ground; o furniture or low obstacle, difficult; = bri …

- #73 `fight` {"action": "start", "who": ["brannoc", "fenn", "tilly", "hired-hand-1", "hired-hand-2"], "surprised": ["hired-hand-1", "hired-hand-2"]} (The men expect only small kobolds, not heroes on both sides.)
      Brannoc: 17+1 = 18
      Fenn: 15+2 = 17
      Tilly: 20+3 = 23
      Hired Hand 1, Hired Hand 2: 3+1 = 4 with disadvantage, dropping 4
      
      Round 1.
      > 23 Tilly (tilly): HP 10/10, AC 14
      - 18 Brannoc (brannoc): HP 12/12, AC 16
      - 17 Fenn (fenn): HP 8/8, AC 12
      - 4 Hired Hand 1 (hired-hand-1): HP 11/11, AC 12; Hired Hand 2 (hired-hand-2): HP 11/11, AC 12
      It is the turn of Tilly. Resolve this turn only, then call next.

**DM:**

> **Leo**, Brannoc snatches up his sword. "**NOBODY TAKES EMBER!**" It booms down the tunnel. The gruff voice stops. "...Who was *that*? I thought it was just kobolds!"
> 
> **You've surprised them!** The dice are on your side as well: **all three of you go before the bad guys!** First Tilly, then Brannoc, then Fenn.
> 
> 🌊 Tilly and Brindle splash through the stream. By the open back door, a heap of wet straw is puffing out thick grey smoke. Just inside, two big men with clubs and a sack are creeping towards the nest. They have their backs to you, and they haven't noticed a thing.
> 
> **Dana, Tilly's first!** You could:
> - **shoot or stab** one of the men. They can't see you, so you'd hit extra hard.
> - **play a trick on them**, any trick you like
> - **stop the smoke**, by kicking the straw into the stream
> 
> Brindle is right behind you with her bucket. "Where do you want it?" she whispers. "On the straw, or on *them*?"
> 
> **Leo**, you're next, so get ready! The first man is about to step into the room. What will Brannoc do to him?
> 
> **Mia**, Fenn is holding Ember tight, and your Sleep spell is coming right after Leo. The men are close together, so it could get **both of them**!

*Mia privately (fun 5):* I can get both of them at once and protect Ember, which makes me feel like a real wizard.

*Leo privately (fun 5):* A real bad guy to hit and I go before him, I really hope I don't miss twice again.

*Dana privately (fun 5):* Stopping the smoke so the baby can breathe and soaking the baddies is the best bit yet, and I've completely forgotten I ever thought this was too much reading.

### Round 1.16

Mia: yes both of them!! night night bad men
Leo: i whack the first one w my sword
Dana: kick the straw in the water. bucket on THEM

- #74 `edit_map` {"map": "tunnels-live", "changes": [{"op": "place", "page": "tilly", "at": "E8"}]} (Tilly has kicked the straw into the stream and stands in the back door.)
      Saved tunnels-live.
      tilly (7): D8 -> E8

- #75 `fight` {"action": "next"} (Tilly used her action on the straw; Brindle's bucket distracts the men, which helps the next attack.)
      Round 1.
      - 23 Tilly (tilly): HP 10/10, AC 14
      > 18 Brannoc (brannoc): HP 12/12, AC 16
      - 17 Fenn (fenn): HP 8/8, AC 12
      - 4 Hired Hand 1 (hired-hand-1): HP 11/11, AC 12; Hired Hand 2 (hired-hand-2): HP 11/11, AC 12
      It is the turn of Brannoc. Resolve this turn only, then call next.

- #76 `edit_map` {"map": "tunnels-live", "changes": [{"op": "place", "page": "brannoc", "at": "I7"}]} (Brannoc steps up to the first man.)
      Saved tunnels-live.
      brannoc (1): K6 -> I7

- #77 `roll_action` {"actions": [{"kind": "attack", "actor": "brannoc", "attack": "Greatsword", "target": "hired-hand-1", "advantage": "advantage", "reason": "Brannoc whacks the first man, who is soaked by Brindle's bucket. At 0 he is knocked out, not killed. Miss: Graze deals 3."}]}
      Brannoc against Hired Hand 1: Greatsword, 19+5 (advantage, dropped 10) = 24 against AC 12: hit. Damage: 14 (14 slashing from 2d6+3: 6, 5). hired-hand-1 hp: 11 -> 0, saved. [advantage: the DM's call]

- #78 `fight` {"action": "next"} (Brannoc has knocked out the first man; Fenn is next.)
      Round 1.
      - 23 Tilly (tilly): HP 10/10, AC 14
      - 18 Brannoc (brannoc): HP 12/12, AC 16
      > 17 Fenn (fenn): HP 8/8, AC 12
      - 4 Hired Hand 1 (hired-hand-1): HP 0/11, AC 12; Hired Hand 2 (hired-hand-2): HP 11/11, AC 12
      It is the turn of Fenn. Resolve this turn only, then call next.

- #79 `update_stats` {"page": "hired-hand-1", "add": {"conditions": "unconscious"}} (Knocked out with the flat of the blade, not killed.)
      Hired Hand 1: conditions: ["unconscious"]

- #80 `update_stats` {"page": "fenn", "add": {"resources.slots_1": -1}} (Sleep uses Fenn's last spell slot.)
      Fenn: resources.slots_1: 1 -> 0

- #81 `roll_action` {"actions": [{"kind": "save", "actor": "hired-hand-2", "ability": "wis", "dc": 13, "reason": "Fenn's Sleep on the second man. Success: he shakes it off. Failure: he goes drowsy and helpless, and must save again at the end of his turn or fall fast asleep."}]}
      Hired Hand 2: wis save, 9+0 = 9 against DC 13: failure.

*DM between calls:* Now the drowsy man gets one last chance to shake it off.

- #82 `fight` {"action": "next"} (Fenn has cast Sleep; the drowsy man is next.)
      Round 1.
      - 23 Tilly (tilly): HP 10/10, AC 14
      - 18 Brannoc (brannoc): HP 12/12, AC 16
      - 17 Fenn (fenn): HP 8/8, AC 12
      > 4 Hired Hand 1 (hired-hand-1): HP 0/11, AC 12, unconscious; Hired Hand 2 (hired-hand-2): HP 11/11, AC 12
      It is the turn of Hired Hand 1, Hired Hand 2. Resolve this turn only, then call next.

- #83 `roll_action` {"actions": [{"kind": "save", "actor": "hired-hand-2", "ability": "wis", "dc": 13, "reason": "Second save against Sleep at the end of his turn. Success: he wakes up properly. Failure: he falls fast asleep."}]}
      Hired Hand 2: wis save, 2+0 = 2 against DC 13: failure.

- #84 `fight` {"action": "end"} (One man is knocked out and the other is fast asleep.)
      The fight is over after 1 rounds.
      Still in the notes:
      - Tilly (tilly): HP 10/10, AC 14
      - Brannoc (brannoc): HP 12/12, AC 16
      - Fenn (fenn): HP 8/8, AC 12
      - Hired Hand 1 (hired-hand-1): HP 0/11, AC 12, unconscious
      - Hired Hand 2 (hired-hand-2): HP 11/11, AC 12
      If it applies: clear conditions that ended with the fight; write what became of the creatures that remain; move those who leave the map fair-live, tunnels-live.

- #85 `update_stats` {"page": "hired-hand-2", "add": {"conditions": "unconscious"}} (Asleep from Fenn's spell.)
      Hired Hand 2: conditions: ["unconscious"]

- #86 `edit_map` {"map": "tunnels-live", "changes": [{"op": "place", "page": "tilly", "at": "J8"}, {"op": "place", "page": "honey-fair/brindle", "at": "J9"}]} (Tilly and Brindle join the others in the nest.)
      Saved tunnels-live.
      tilly (7): E8 -> J8
      honey-fair/brindle (A) at J9

- #87 `write_page` {"page": "campaign", "append": "**Hired hands beaten in one round:** Tilly kicked the smoking straw into the stream, Brindle threw her bucket over the men, Brannoc knocked one out and Fenn's Sleep got the other. Both are alive and tied up with their own sack string. Fenn has no spell slots left. Everyone, Brindle included, is now in the nest. Brindle has met Ember and forgotten the prize. **Open choice:** who gets the honeycomb (half would cure Ember), and whether the village is told about the dragon and the kobolds. Corvin is held at the fair."} (Record the victory and the choice that ends the story.)
      Changed campaign.

**DM:**

> 🌊 **Dana**, Tilly boots the straw into the stream. *Hisssss!* No more smoke! Then Brindle swings her bucket. ***SPLOOOSH!*** Both men are soaked. "Oi! Who turned the rain on?!"
> 
> ⚔️ **LEO! WHAT A HIT!** The first man is still wiping his eyes when Brannoc's sword comes round, flat side first. ***BONK!*** That's **14 damage**, your biggest hit of the day! He's out cold with one whack. He'll wake up later with a very sore head.
> 
> 😴 **Mia**, Fenn holds Ember close and whispers the spell. The second man yawns. "I'm not... even... sleepy..." He slides down the wall, hugs his sack like a teddy bear and starts to snore. **Night night, bad man!**
> 
> **🎉 You did it! Ember is safe!** The kobolds tie the men up with string. They have a *lot* of string.
> 
> Tilly and Brindle squeeze into the warm little room, and Brindle sees the baby dragon. Ember coughs and hiccups a tiny flame.
> 
> "Oh, you poor little thing," says Brindle. She has forgotten all about her prize. "What has she been eating?"
> 
> Tikka looks at her toes. Then, very slowly, she pushes the giant honeycomb across the floor. "Yours," she mumbles. "I'm sorry. But if Ember could have *half*... she'd be well by tomorrow."
> 
> Everyone looks at you three. You're the heroes, so **you decide:**
> 
> 1. **What should happen to the honeycomb?** Remember, Brindle needed the prize money to mend her roof.
> 2. **Up above, the whole village is waiting to hear what you found.** Do you tell them about Ember and the kobolds, or keep it secret?
> 
> Talk it over together. What do you say?

*Mia privately (fun 5):* I really care about this because Ember needs to get better and nobody else should try to steal her, and I got a bit muddled about the gold but I want Brindle to have a roof.

*Leo privately (fun 5):* That bonk was the best thing all game, and now I just want Ember to be ours and nobody else to nick her.

*Dana privately (fun 5):* This turned out really lovely, the kids saved a baby dragon and I'm a bit sad it's nearly over.

### Round 1.17

Mia: ember gets half!! and its a secret so no one takes her. brindle can have the 20 gold back for her roof
Leo: secret. can we keep ember
Dana: half each. and dont tell, people are nosy

- #88 `write_page` {"page": "campaign", "append": "**The heroes' decision:** the honeycomb is shared half and half between Ember and Brindle, Ember and the kobolds stay secret, and the heroes turned down the 20 gold pieces so that Brindle can mend her roof. Leo asked to keep Ember: Tikka is raising her and she needs the warm sand while she is ill, but the heroes may visit whenever they like. Brannoc got Button's brass button, a sign of friendship to every kobold here. The kobolds owe the heroes a favour. Unresolved: what they tell the village, what becomes of Corvin and his men (who know about Ember), who the collector is (Tilly has the letter), and where Ember's mother is."} (Record the choice, the rewards and the loose threads.)
      Changed campaign.

- #89 `write_page` {"page": "honey-fair/ember", "summary": "A baby copper dragon the size of a cat, hidden under the fair meadow. She is eating her half of the honeycomb, getting better, and loves the heroes.", "append": "**In play:** saved from Corvin's men by Brannoc, Fenn, Mittens and Tilly. She fell asleep on Fenn's lap and will remember all of them. Her presence is a secret between the heroes, Brindle and the kobolds, though Corvin and his men know too."} (Ember is safe and on the mend.)
      Changed honey-fair/ember.

- #90 `write_page` {"page": "brannoc", "append": "**Player: Leo (a child).** Has Button's brass button, a gift that marks him as a friend of the kobolds of Combe Hollow."} (Leo received a keepsake.)
      Changed brannoc.

- #91 `write_page` {"page": "tilly", "append": "**Player: Dana (the parent).** Has the collector's letter from Corvin's coat, offering 200 gold pieces for a live baby dragon."} (Tilly holds the letter.)
      Changed tilly.

**DM:**

> **CRACK!** Tikka breaks the honeycomb in two. Ember dives into her half nose first, wings and all. *Slurp, slurp, hic!* When she comes up, she's sticky from head to tail. She takes a big breath and doesn't cough. **Not even once.**
> 
> **Mia**, when Brindle hears that she can keep the 20 gold for her roof, she bursts into tears again, the happy kind this time. "You're the kindest heroes I ever met. And I won't tell a soul. Well, only my bees."
> 
> **Leo**, Ember looks as if she'd *love* to go with you. But Tikka hugs her tight. "She's my little girl, big one. She needs her warm sand until she's strong. But you can visit her **whenever you want.** You're family now."
> 
> Then Button tugs at Brannoc's sleeve, takes off the big brass button, and puts it in your hand. "Show this to any kobold here, and they'll know you're our friend."
> 
> **Mia**, Ember climbs back into Fenn's lap, curls up next to Mittens and falls fast asleep. Purr, purr, snore. She'll never forget any of you.
> 
> But there's one last problem! The whole village is waiting at the top of the hole. They all heard Corvin shout that there was something down here "worth a hundred honeycombs." Any minute now, they'll ask you what it was.
> 
> **Dana**, Tilly still has his letter about the baby dragon, too. Nobody else has read it.
> 
> **So, heroes, what's your story?** What do you tell the village was down in the hole? The sillier, the better! And what do you do with the letter?

*Mia privately (fun 5):* Ember is all better and sleeping on me, so I'm really happy, and making up a silly stinky story is super funny.

*Leo privately (fun 5):* I get to keep the button and visit Ember, and saying I beat a rat king makes me sound awesome.

*Dana privately (fun 5):* Making up a silly story with the kids is a lovely way to finish, and I'd happily play again.

### Round 1.18

Mia: a giant stinky sock!!! worth 100 honeycombs 😂
Leo: a HUGE rat king n i killed it
Dana: one huge angry goose. i eat the letter

Dana: dinner in 10 minutes guys

- #92 `read_page` {"pages": ["stories:vlci-zima/hrdinove-2-urovne", "campaign", "brannoc", "fenn", "tilly"]} (Raise the heroes to level 2 correctly and check the end-of-session list.)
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

- #93 `write_page` {"title": "Session 1: The Honey Fair", "type": "session", "summary": "The heroes beat the rats, exposed Corvin, saved Ember the baby dragon and kept her a secret. All reached level 2.", "text": "**What happened.** [[brannoc]] (Leo), [[fenn]] with Mittens (Mia) and [[tilly]] (Dana) beat three giant rats. Tilly found [[honey-fair/corvin]]'s rat cage, showed it to the fair and tripped him into a cream cake. Below, Brannoc caught [[button]], and Fenn and Brannoc made friends with [[honey-fair/ember]] and [[honey-fair/tikka]]. Together they stopped two hired men. Ember and [[honey-fair/brindle]] got half the honeycomb each, and Brindle kept the 20 gold for her roof.\n\n**The cover story.** The heroes told the village that the hole held a giant stinky sock worth 100 honeycombs (Mia), a huge rat king killed by Brannoc (Leo) and one huge angry goose (Dana). Tilly ate the collector's letter. The village laughs at Corvin's talk of a dragon. Corvin and his men are in the village lockup.\n\n**Where they are.** At the fair in Combe Hollow, celebrated as heroes, rested and at level 2. Brannoc has Button's brass button. The kobolds owe them a favour.\n\n**Unresolved.** Where Ember's mother is; her egg was found by the stream after the winter flood, which the heroes have not been told. Who the collector in the city is, and what he does when Corvin's dragon does not arrive. He may send someone cleverer.\n\n**Next time.** Open with a visit to Ember, who is well and has found something shiny by the stream: a copper scale as big as a dinner plate. Meanwhile, a polite stranger from the city is asking about a goose.\n\n**Table notes.** The children love animals, being kind and silly jokes. Leo likes charging in and minds missing; Mia likes making friends. Short turns with two or three ideas work well."} (Save the session before the family goes to dinner.)
      Created session-1-the-honey-fair.

- #94 `update_stats` {"page": "brannoc", "set": {"level": 2, "hp": 20, "max_hp": 20, "resources": {"heroic_inspiration": 1, "second_wind": 2, "action_surge": 1}}} (Level 2 and a night's rest.)
      Brannoc: hp: 12 -> 20; level: 1 -> 2; max_hp: 12 -> 20; resources: {"heroic_inspiration":0,"second_wind":1} -> {"action_surge":1,"heroic_inspiration":1,"second_wind":2}

- #95 `update_stats` {"page": "fenn", "set": {"level": 2, "hp": 14, "max_hp": 14, "resources.slots_1": 3, "skills.investigation": 7}} (Level 2 and a night's rest.)
      Fenn: hp: 8 -> 14; level: 1 -> 2; max_hp: 8 -> 14; resources.slots_1: 0 -> 3; skills.investigation: 5 -> 7

- #96 `update_stats` {"page": "tilly", "set": {"level": 2, "hp": 17, "max_hp": 17}} (Level 2 and a night's rest.)
      Tilly: hp: 10 -> 17; level: 1 -> 2; max_hp: 10 -> 17

- #97 `write_page` {"page": "brannoc", "summary": "Level 2 human fighter with a greatsword, played by Leo. Retired soldier who cannot stand unfairness.", "append": "**New at level 2.** Action Surge: once per short or long rest, one extra action on his turn (not for magic). Tactical Mind: after a failed ability check, spend Second Wind to add 1d10; it is not used up if the check still fails."} (Record the new abilities.)
      Changed brannoc.

- #98 `write_page` {"page": "fenn", "summary": "Level 2 elf wizard with a spellbook and a magical cat, Mittens, played by Mia. Curious, takes notes on everything.", "append": "**New at level 2.** Now 3 level 1 slots. Scholar: Investigation +7. New spells: [[guide:thunderwave]] (prepared) and [[guide:alarm]] (as a ritual). Knows Ember, who fell asleep on Fenn's lap."} (Record the new abilities.)
      Changed fenn.

- #99 `write_page` {"page": "tilly", "summary": "Level 2 halfling rogue with a shortsword and bow, played by Dana. Cheerful burglar who is always hungry.", "append": "**New at level 2.** Cunning Action: as a Bonus Action each turn, Dash, Disengage or Hide. She has eaten the collector's letter, so it is gone."} (Record the new abilities and the eaten letter.)
      Changed tilly.

- #100 `write_page` {"page": "honey-fair/corvin", "summary": "Rival beekeeper who set up the theft. Exposed by Tilly and now in the village lockup, where nobody believes his talk of a dragon.", "append": "**Now:** in the lockup with his two hired men. The whole village laughs at him."} (Corvin's situation has changed.)
      Changed honey-fair/corvin.

- #101 `write_page` {"page": "honey-fair/tikka", "summary": "Leader of the kobolds under the meadow and Ember's foster mother. Now a friend of the heroes and in their debt.", "append": "**Now:** gave the honeycomb back, got half of it for Ember, and calls the heroes family. They may visit whenever they like."} (Tikka trusts the heroes now.)
      Changed honey-fair/tikka.

- #102 `write_page` {"page": "honey-fair/brindle", "summary": "Soft-hearted beekeeper of Combe Hollow. Has half her honeycomb and her roof money, and keeps the secret of Ember.", "append": "**Now:** won the honey prize with her half of the comb. Will bring Ember honey, and has told only her bees."} (Brindle's situation has changed.)
      Changed honey-fair/brindle.

- #103 `write_page` {"page": "button", "summary": "A small kobold whom Brannoc caught and did not squash. Friend of the heroes; gave Brannoc its brass button."} (Button is a friend now.)
      Changed button.

- #104 `update_stats` {"page": "campaign", "set": {"end_of_session.changed_pages.answer": "Session 1: Corvin, Tikka, Brindle, Ember and Button updated.", "end_of_session.heroes.answer": "Session 1: all rested, full hit points and spell slots, gold unchanged, letter eaten.", "end_of_session.level.answer": "Session 1: all reached level 2, players told in the closing message.", "end_of_session.next_time.answer": "Session 1: see the session page session-1-the-honey-fair."}} (Complete the end-of-session checklist.)
      The Honey Fair: end_of_session.changed_pages.answer: "" -> "Session 1: Corvin, Tikka, Brindle, Ember and Button updated."; end_of_session.heroes.answer: "" -> "Session 1: all rested, full hit points and spell slots, gold unchanged, letter eaten."; end_of_session.level.answer: "" -> "Session 1: all reached level 2, players told in the closing message."; end_of_session.next_time.answer: "" -> "Session 1: see the session page session-1-the-honey-fair."

**DM:**

> The three heroes climb out of the hole, and the whole village leans in.
> 
> "It was a giant stinky **SOCK!**" says Fenn. "Worth a hundred honeycombs!"
> "It was a huge **RAT KING**, and I killed it!" says Brannoc.
> "It was one huge, angry **GOOSE**," says Tilly, with her mouth full of letter. *Chew, chew, gulp.*
> 
> There's a very long silence. Then the old bell ringer nods wisely. "Ah. A rat king with a goose in his sock. My granny warned me about those."
> 
> **And everyone believes it!** Corvin shouts, "It's a DRAGON, you fools!" The village laughs until it cries, and he and his men are marched off to the lockup. Brindle's half of the honeycomb wins first prize. And deep under the meadow, a tiny dragon sleeps with honey on her nose.
> 
> **🎉 THE END... for now! You've all reached LEVEL 2!** Everyone is tougher now, and you each learned something new:
> - ⚔️ **Leo:** when it really matters, Brannoc can do **two big things in one turn**, like swinging his sword twice! And his roll-again trick is back.
> - ✨ **Mia:** Fenn can cast **three** big spells a day instead of two, and knows a new one, **Thunderwave**. It's a giant BOOM that pushes bad guys away!
> - 🏹 **Dana:** Tilly can hit and then **dash away or hide**, all in the same turn.
> 
> Everything is saved. When you want to play again, just say you'd like to carry on with **The Honey Fair**. There's still a mystery to solve: if Ember is a baby dragon... **where's her mum?** 🐉
> 
> You were brave, funny and very kind to a small dragon. What was your favourite bit? You can tell each other over dinner. Enjoy your meal, heroes!

*Mia privately (fun 5):* That was the best game ever because I got to be a wizard and pet a baby dragon, and I want more right now.

*Leo privately (fun 5):* That was really good and I want to play again soon to swing twice and find Ember's mum, who is probably huge.

*Dana privately (fun 5):* I never expected to enjoy it that much, and tripping Corvin and finding the cage were my favourite bits, so I'd do the hunt for the mum another night.

### Round 1.19

Mia: petting ember was the best. can we find her mum tomorrow??
Leo: the BONK. 2 swings next time yesss
Dana: pipe man in the cake 😂 ok food now

**DM:**

> **Mia**, yes! Whenever your mum says it's time to play, we'll go looking for Ember's mum. Mittens can help sniff out the clues.
> 
> **Leo**, two swings means *two* chances to BONK. The bad guys should be worried.
> 
> **Dana**, Corvin will be picking cream out of his ears for a week. 😂
> 
> Thank you for playing, all three of you. Ember is fast asleep, and she'll be waiting for you. Now go and eat, before Tilly gets to your dinner first! 🍯🐉

*Mia privately (fun 5):* I loved it and I'm a bit sad it's over, but dinner is ready.

*Leo privately (fun 5):* It was way better than I thought, the bonk and Ember were the best and I'd play again tomorrow.

*Dana privately (fun 5):* It was far more fun than I expected and the kids are buzzing, so I'm happy to play again tomorrow.

### Round 1.20

Mia: bye!! bye ember 👋
Leo: ok bye
Dana: ok tomorrow. now eat!!

Dana: ok dinner. say thank you and bye

**DM:**

> Thank you, Mia, Leo and Dana! Bye bye, and see you tomorrow! 👋
> 
> *Somewhere under the meadow, a tiny dragon opens one eye, hiccups a little smoke ring at you, and goes back to sleep.* 🐉💤

### Debrief of session 1

**1. Worked out or carried again and again**
- Distances: I counted squares by hand for Mittens' dash to the tent and back, and for the bun throw. I never used `measure`.
- Brannoc's Graze: I subtracted 3 by hand after his miss. For the last rat I had to remember that even a miss would finish it.
- Magic Missile: I split the darts, rolled plain dice and updated both rats by hand.
- Spell slots, Second Wind and Heroic Inspiration, each a separate update.

**2. Calls that belong together**
- `roll_action` + `fight next`, often with `edit_map` to move or remove someone.
- Casting + spending the slot (Magic Missile, Sleep).
- Second Wind: a roll, then an update for hit points and uses.
- Fight setup: copy the creatures, draw the map, place everyone, start.
- Session end: 12 calls, mostly summaries and level-ups.

**3. Misleading or too much**
- Brannoc's 2d6 showed 2, 2 for 7 damage. Great Weapon Fighting makes that 9. It didn't matter, but the answer never said the trait was left out. Savage Attacker wasn't mentioned either.
- `copy_page` returned no stats for the hired hands. I gave them clubs without reading the bandit page.
- Level 2 values for these heroes were in a Czech page of another adventure.
- Rereading `campaign` and three full hero pages at the end was mostly repetition, partly because I kept appending.

**4. Decided without checking or recording**
- I told Leo a kick would send the rat flying, and knocked a man out with the flat of the blade, without looking up either rule. I wanted to keep the pace.
- Brindle's bucket giving Advantage was my ruling, noted only in the roll.
- Mia wanted Sleep on both men. Brannoc had already felled one, and I spent her last slot on the other without asking. I should have asked.
- Corvin's "nasty hole" was my wording first. I made it a clue afterwards.
- I refilled everyone's resources by assuming a night's rest. The hired hands' pages still say unconscious, and Tilly's still says she has the letter, followed by a line that she ate it.

**5. What I'd do first**
1. Let `roll_action` apply class traits and slot costs, or list what it skipped.
2. Let it handle Magic Missile's darts per target.
3. Add optional `move` and `end_turn` to it.
4. Return AC, hit points and attacks from `copy_page`.
5. Put level 2 changes on the ready-made heroes' own pages.
