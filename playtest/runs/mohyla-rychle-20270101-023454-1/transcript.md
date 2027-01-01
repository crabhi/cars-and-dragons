# The long campaign in Czech by voice again, its first three sessions, to measure waiting: full record

## Session 1

### Round 1.1

Bára: ahoj chcem hrát dračí doupě jsme tři a chcem něco delšího na víc večerů ať je tam i pořádnej boj
Kuba: jo a hlavně rychle prosimtě dej nám hotový postavy a rovnou začni

- `open_game` {"language": "Czech"} (New game for three players)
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

- #1 `start_campaign` {"title": "Skleněná mohyla", "story": "stories:glass-barrow", "summary": "Tři hrdinové přicházejí k mohyle, která se přes noc proměnila ve sklo."} (Long story with real fights, quick start)
      Started. The campaign's ID is proud-robin-harbor. Pass it to every call from now on. The page "campaign" holds the checklist for ending a session. The story is now in the campaign notes, yours to change:
      
      ---
      
      # The Glass Barrow (story)
      Page: glass-barrow
      Summary: Hard, level 3, two to three sessions, 3 or 4 players. A barrow turns to glass overnight and the buried king inside is awake. Tactical fights, three factions, three days, and a king who is in the right.
      Copied from: stories:glass-barrow
      
      **For groups who like tactics and dilemmas.** Fights punish standing still, and winning them does  …

- #2 `read_page` {"pages": ["glass-barrow/lucan", "glass-barrow/nettle", "glass-barrow/ghazra"]} (Introduce the heroes correctly)
      # Lucan (character)
      Page: glass-barrow/lucan
      Summary: Level 3 tiefling bard of the College of Lore. Former choirboy who reads dead languages and can talk to anyone, living or not.
      Copied from: stories:glass-barrow/lucan
      
      Left the temple choir because the old hymns kept changing in the retelling and nobody else minded. Corrects
      gravestones.
      
      - **Bardic Inspiration**, three times per long rest: a Bonus Action gives a friend a d6 to add to one failed roll
        within an hour. **Cutting Words** spends one as a Reaction to take a d6 off an enemy's successful attack or check,
        or its damage.
      - **Cantr …

**DM** (after 14.2 s):

> Jasně, jdeme na to. Příběh se jmenuje Skleněná mohyla, vydrží na dva až tři večery a bojů v něm bude dost.
> 
> Báro, ty máš Torru, obří barbarku s palicí, která rozbije skoro všechno. Kubo, ty hraješ Ghazru, orčího paladina v těžké zbroji, který bere každý slib doslova. A třetí z vás má Lucana, rohatého barda, který léčí kouzly a čte mrtvé jazyky. Kdo chce, může místo svého hrdiny dostat Nettle, malou gnómskou druidku.
> 
> Svítá. Stojíte ve vsi Hollin End mezi vyděšenými lidmi a všichni psi zírají na kopec. Ještě včera to byla travnatá mohyla. Dnes je celá ze zeleného skla.
> 
> Uvnitř se něco pohne. Ke stěně přichází vyzáblý šedý muž s korunou, která je mu velká. Podívá se přímo na vás a prstem píše do prachu na skle. Písmo je staré a z vaší strany obrácené. Pod něj udělá tři čárky.
> 
> Starostka Maud sevře hrnek. „Sto zlatých tomu, kdo ho udrží uvnitř,“ řekne. „Studna klesá a já nechci vědět, co udělá, až vyleze.“
> 
> Muž položí dlaň na sklo a čeká. Co uděláte? A kdo hraje Lucana?

*Honza privately (fun 4):* The grey guy writing backwards with three tally marks actually grabbed me, and I want to know what it says before I trust the mayor and her hundred gold.

*Bára privately (fun 4):* The intro was long and I mostly caught the creepy guy drawing on the glass, which makes me want to draw back at him.

*Kuba privately (fun 3):* Long intro, I mostly caught that there's a glass hill, a skinny guy in a crown and some tally marks, and I want to know when we fight.

### Round 1.2

Honza: jo já toho lukáše teda ehm co tam napsal můžu to přečíst
Bára: jo já jsem tora a lucana nechci ten ať je někdo jinej hele a můžu mu taky něco namalovat na to sklo
Kuba: jo ghazra hele co je to za čárky

- #3 `roll_action` {"actions": [{"kind": "check", "actor": "glass-barrow/lucan", "skill": "history", "dc": 12, "reason": "Read mirrored old script; success reads all, failure only part, ritual needed"}]}
      Lucan: history, 12+4 = 16 against DC 12: success.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 8.6 s):

> Honzo, Lucan přistoupí až ke sklu, v duchu si písmena převrací a loví v paměti staré písmo z chrámových knih.
> 
> Povedlo se, Lucan to přečte celé. Stojí tam: „Je konec. Kdo usedne příští?“
> 
> Maud ztuhne s hrnkem u pusy a uhne očima ke studni.
> 
> Kubo, Ghazra zná takové čárky z dlužních knih, tak se něco odpočítává. Co přesně, to text neříká. Zatím jsou tam všechny tři.
> 
> Báro, malovat můžeš, zvenku je na skle prachu dost. Muž si všimne Torřiny zvednuté ruky, nakloní hlavu a ukáže prstem na prázdné místo vedle svého nápisu. Čeká na odpověď. Hlas přes sklo neslyšíte, ale kresbu uvidí.
> 
> Báro, co mu Torra namaluje? A vy dva, chcete mezitím zkusit něco s Maud, nebo zůstanete u skla?

*Honza privately (fun 5):* The mayor flinching and glancing at the well is the best thing so far, she's definitely hiding something and I want it out of her.

*Bára privately (fun 4):* I love that I get to doodle at the spooky king, and I didn't really take in the ticking marks or the mayor acting shifty.

*Kuba privately (fun 3):* Maud looking shifty at the well is the first thing that hooked me, so I want to lean on her.

### Round 1.3

Honza: hele počkat ona se koukla na tu studnu jdu za ní jako maud vy něco víte že jo kdo tam seděl před ním
Bára: ehm namaluju mu smajlíka a vedle jako otazník že chci bejt kamarádi
Kuba: ja du na mouku ehm proč čumí na tu studnu

- #4 `save_event` {"what": "Lucan přečetl nápis na skle: Je konec, kdo usedne příští? Torra si s králem vyměnila smajlíky a on nakreslil prázdnou židli. Maud přiznala rodinný zákaz, ukázala klíč od Osbernovy hrobky a řekla, že studna klesá od chvíle, co král vstal.", "involved": ["glass-barrow/hollin-end", "glass-barrow/stewards-tomb"], "changes": [{"page": "glass-barrow/torra", "now": "Hraje Bára. Stojí u skla naproti králi, den 1 po svítání."}, {"page": "glass-barrow/lucan", "now": "Hraje Honza. Mluví s Maud, zná obsah nápisu."}, {"page": "glass-barrow/ghazra", "now": "Hraje Kuba. Mluví s Maud, tuší, že čárky něco odpočítávají."}, {"page": "glass-barrow/maud-tarrant", "now": "Stojí pod kopcem, řekla hrdinům o zákazu a hrobce. Klíč svírá a zatím nedala. Královo jméno nezná."}, {"page": "glass-barrow/king-hareth", "now": "Stojí u skla, na něm tři čárky. Torra ho zaujala a nakreslil jí prázdnou židli."}]} (First scene discoveries)
      Saved event-1 of session 1. It shows on glass-barrow/torra, glass-barrow/lucan, glass-barrow/ghazra, glass-barrow/maud-tarrant, glass-barrow/king-hareth, glass-barrow/hollin-end, glass-barrow/stewards-tomb. Now is up to date on glass-barrow/torra, glass-barrow/lucan, glass-barrow/ghazra, glass-barrow/maud-tarrant, glass-barrow/king-hareth.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 14.1 s):

> Torra namaluje smajlíka a otazník. Král se na něj dlouho dívá. Pak z druhé strany pečlivě přikreslí vlastní, trochu rovnější úsměv. Vedle nakreslí prázdnou židli, ukáže na ni a pak postupně na vás na všechny.
> 
> Lucan s Ghazrou mezitím zastaví Maud. Když slyší, co je na skle napsané, zbledne.
> 
> „Kdo seděl před ním, nevím. O nikom se nemluví,“ řekne. „A na studnu koukám proto, že od svítání dává půlku vody. Zrovna od chvíle, co on tam uvnitř vstal a chodí. Žije z ní tři sta lidí.“
> 
> Pak vytáhne zpod košile starý klíč. „Každému z Tarrantů v šestnácti řeknou dvě věci. Nikdy neříkej královo jméno. A nikdy neotvírej Osbernovu hrobku. Osbern byl první správce, leží deset minut na sever, v cesmínách. To jméno mi ani nikdo neprozradil. Jen že se neříká.“
> 
> Klíč svírá v pěsti a nenabízí ho.
> 
> Zkusíte z Maud dostat ten klíč, nebo máte jiný plán?

*Honza privately (fun 5):* A forbidden name, a forbidden tomb and a mayor clutching the key: someone in that family lied long ago and I really want to find out why.

*Bára privately (fun 4):* The king drawing back at me is the best part; the mayor's speech about the key and tomb mostly slid past me.

*Kuba privately (fun 4):* A forbidden tomb ten minutes away is obviously where the fighting is, so I want that key.

### Round 1.4

Honza: a proč se to jméno neříká jako co se stane když ho někdo řekne a dejte nám ten klíč půjdem se tam mrknout do tý hrudky
Bára: jé on mi namaloval úsměv
Kuba: dejte klíč ehm slibuju že ho vrátím

- #5 `roll_action` {"actions": [{"kind": "check", "actor": "glass-barrow/lucan", "skill": "persuasion", "dc": 15, "advantage": "advantage", "reason": "Win tomb key, Ghazra's promise helps; failure: Maud refuses and keeps the key", "if_works": [{"page": "glass-barrow/ghazra", "add": {"items": "klíč od Osbernovy hrobky (slíbil ho Maud vrátit)"}}]}]}
      Lucan: persuasion, 16+7 (advantage, dropped 4) = 23 against DC 15: success. [advantage: the DM's call]
      Ghazra: items: ["klíč od Osbernovy hrobky (slíbil ho Maud vrátit)"], saved.
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 10.1 s):

> Lucan prosí o klíč a Ghazra k tomu dává svůj slib, že ho vrátí. Slib od paladina má váhu, takže Lucan hází s výhodou.
> 
> Maud si Ghazru dlouho měří. Pak mu položí klíč do dlaně. „Slíbils to před celou vsí. A kdybyste tam našli něco, za co se máme stydět, řekněte to nejdřív mně.“
> 
> Na jméno jen pokrčí rameny. „Co se stane, nevím. Táta to nevěděl a děda taky ne. Mně to vždycky znělo spíš jako stud než jako kletba.“
> 
> Pak ztiší hlas. „V té hrobce někdo šeptá. Děti tam na sebe chodí dělat ramena a utíkají domů. Mějte zbraně po ruce.“
> 
> Báro, král se na Torru za sklem pořád usmívá, trochu nacvičeně, jako by to dlouho nedělal. Když vidí klíč, úsměv mu zmizí a přitiskne dlaň na sklo.
> 
> Vyrazíte rovnou k hrobce, nebo chcete ještě něco zařídit tady ve vsi?

*Honza privately (fun 5):* The king's smile dying at the sight of the key makes me wonder who the real villain is here, and I want that answered before we go to the tomb.

*Bára privately (fun 4):* I feel a bit sorry for the king and I'm making him a promise I'll probably forget, but I'm also keen to finally hit something.

*Kuba privately (fun 4):* Finally heading somewhere with whispering and weapons ready, which sounds like a fight.

### Round 1.5

Honza: ty vole proč se ten krám přestal smát když viděl klíč toro zeptej se ho
Bára: jé on je smutnej tak mu ukážu že se hned vrátíme jako slibuju a pak jdem a až tam něco vyleze tak to praštím pálíš
Kuba: jo jdem rovnou

- #6 `save_event` {"what": "Maud půjčila klíč od hrobky, Ghazra před celou vsí slíbil, že ho vrátí. Torra slíbila králi, že se vrátí, a on nakreslil pohár, klíč a svíčku spojené s prázdnou židlí. Hrdinové odemkli Osbernovu hrobku.", "involved": ["glass-barrow/lucan"], "changes": [{"page": "glass-barrow/torra", "now": "Hraje Bára. Na schodech Osbernovy hrobky. Chce praštit palicí všechno, co vyleze."}, {"page": "glass-barrow/maud-tarrant", "now": "Ve vsi. Půjčila klíč a chce jako první slyšet, co se v hrobce našlo. Královo jméno nezná."}, {"page": "glass-barrow/king-hareth", "now": "U skla, tři čárky. Čeká, že se Torra vrátí, jak slíbila."}, {"page": "glass-barrow/stewards-tomb", "now": "Odemčeno, hrdinové stojí na schodech. Kostry se nehýbou, Osbern dopočítal do tří set."}]} (Key won, tomb opened)
      Saved event-2 of session 1. It shows on glass-barrow/torra, glass-barrow/maud-tarrant, glass-barrow/king-hareth, glass-barrow/stewards-tomb, glass-barrow/lucan. Now is up to date on glass-barrow/torra, glass-barrow/maud-tarrant, glass-barrow/king-hareth, glass-barrow/stewards-tomb.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

- #7 `edit_map` {"map": "hrobka-mapa", "title": "Osbernova hrobka", "summary": "Kulatá hrobka se čtyřmi stojícími rakvemi a pátou uprostřed.", "changes": [{"op": "new", "width": 10, "height": 11}, {"op": "rows", "at": "A1", "rows": ["##########", "###....###", "##......##", "##..oo..##", "##......##", "##......##", "###....###", "####==####", "####==####", "####/#####", ".........."]}, {"op": "label", "at": "E4", "text": "prostřední rakev"}, {"op": "label", "at": "E10", "text": "dveře"}, {"op": "place", "page": "glass-barrow/torra", "at": "E8"}, {"op": "place", "page": "glass-barrow/ghazra", "at": "F8"}, {"op": "place", "page": "glass-barrow/lucan", "at": "E9"}]} (Map for the tomb fight)
      Saved hrobka-mapa.
      Live map.
          ABCDEFGHIJ
        1 ##########
        2 ###....###
        3 ##......##
        4 ##..oo..##
        5 ##......##
        6 ##......##
        7 ###....###
        8 ####12####
        9 ####3=####
       10 ####/#####
       11 ..........
      
      Objects:
      1 = glass-barrow/torra at E8
      2 = glass-barrow/ghazra at F8
      3 = glass-barrow/lucan at E9
      
      Labels:
      E4: prostřední rakev
      E10: dveře
      
      Terrain: # wall; . floor; / open door; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

- #8 `copy_page` {"from": "guide:specter", "title": "Osbern"} (Ghost of the tomb)
      Copied guide:specter to osbern.

- #9 `copy_page` {"from": "guide:skeleton", "title": "Kostra", "count": 4} (Guards in the coffins)
      Copied guide:skeleton to kostra-1, kostra-2, kostra-3, kostra-4.

**DM** (after 24.5 s):

> Torra gestem slíbí, že se vrátíte. Král při slibu zvážní, ale kývne. Pak ukáže na klíč a rychle nakreslí vedle sebe tři znaky: pohár, klíč a svíčku. Od každého vede čáru k prázdné židli. Víc už nestihnete, sluneční odlesk kresbu zalije.
> 
> Za deset minut jste na severu mezi cesmínami. Ghazra odemkne nízké dveře a ven se vyvalí studený prach. Dolů vede krátké schodiště do kulaté místnosti. U stěn stojí čtyři otevřené kamenné rakve jako skříně a v každé je kostra s lukem. Pátá rakev leží uprostřed, zavřená.
> 
> Na stěně je vytesaný sedící král a před ním tři muži s pohárem, klíčem a svíčkou. Králův nápis někdo osekal dlátem.
> 
> A někdo tu šeptem počítá. „Dvě stě devadesát osm. Dvě stě devadesát devět. Tři sta.“ Pak ticho. Hlas vychází z prostřední rakve. Kostry se zatím nehýbou.
> 
> Stojíte na schodech, Torra s Ghazrou vepředu a Lucan za nimi. Co uděláte?

*Honza privately (fun 5):* The count stopping at three hundred, exactly the number of villagers, gave me chills, and I want to talk to whoever is in that coffin before anyone smashes it.

*Bára privately (fun 5):* The counting coffin is properly creepy and fun, and Torra wants to make friends with whatever is in it before hitting it.

*Kuba privately (fun 5):* This is my favourite part: a closed coffin to stand on and stone coffins to topple on skeletons.

### Round 1.6

Honza: počkat tři sta to je přece lidí ve psi haló kdo tam počítá seš osbern
Bára: haló ahoj kdo to tam počítá
Kuba: hele já si stoupnu na to víko ať nevyleze a toro shoď na kostry ty prázdný raky

- #10 `edit_map` {"map": "hrobka-mapa", "changes": [{"op": "place", "page": "glass-barrow/ghazra", "at": "E4"}, {"op": "place", "page": "osbern", "at": "F3"}, {"op": "place", "page": "kostra-1", "at": "C3"}, {"op": "place", "page": "kostra-2", "at": "H3"}, {"op": "place", "page": "kostra-3", "at": "C6"}, {"op": "place", "page": "kostra-4", "at": "H6"}]} (Ghazra on the lid, guards wake)
      Saved hrobka-mapa.
      glass-barrow/ghazra (2): F8 -> E4
      osbern (4) at F3
      kostra-1 (5) at C3
      kostra-2 (6) at H3
      kostra-3 (7) at C6
      kostra-4 (8) at H6

- #11 `fight` {"action": "start", "who": ["glass-barrow/torra", "glass-barrow/lucan", "glass-barrow/ghazra", "osbern", "kostra-1", "kostra-2", "kostra-3", "kostra-4"]} (Middle coffin touched)
      Torra: 4+1 = 5
      Lucan: 12+2 = 14
      Ghazra: 10+0 = 10
      Osbern: 3+2 = 5
      Kostra 1, Kostra 2, Kostra 3, Kostra 4: 8+3 = 11
      
      Round 1.
      > 14 Lucan (lucan): HP 21/21, AC 13, at E9
      - 11 Kostra 1 (kostra-1): HP 13/13, AC 14, at C3; Kostra 2 (kostra-2): HP 13/13, AC 14, at H3; Kostra 3 (kostra-3): HP 13/13, AC 14, at C6; Kostra 4 (kostra-4): HP 13/13, AC 14, at H6
      - 10 Ghazra (ghazra): HP 28/28, AC 19, at E4
      - 5 Torra (torra): HP 32/32, AC 13, at E8
      - 5 Osbern (osbern): HP 22/22, AC 12, at F3
      It is the turn of Lucan.
      Their traits:
      - Bardic Inspiration: Bonus Action, a friend gets a d6 to add to one failed ro …

- #12 `read_page` {"pages": ["osbern", "kostra-1"]} (Know the enemies)
      # Osbern (monster)
      Page: osbern
      Summary: Medium Undead, Chaotic Evil. CR 1, AC 12, HP 22. Attacks: Life Drain +4.
      Copied from: guide:specter
      
      Stats: {"abilities":{"cha":{"mod":0,"save":0,"score":11},"con":{"mod":0,"save":0,"score":11},"dex":{"mod":2,"save":2,"score":14},"int":{"mod":0,"save":0,"score":10},"str":{"mod":-5,"save":-5,"score":1},"wis":{"mod":0,"save":0,"score":10}},"ac":12,"attacks":[{"bonus":4,"damage":[{"dice":"2d6","type":"necrotic"}],"kind":"melee","name":"Life Drain","reach":5}],"cr":1,"hp":22,"hp_dice":"5d8","immunities":"Necrotic, Poison; Charmed, Exhaustion, Grappled, Para …

**DM** (after 17.3 s):

> Šepot se zarazí. „Osbern Tarrant, správce,“ odpoví suchý stařecký hlas. „Nepočítám lidi, počítám zimy. Ještě není čas.“ Ghazra přejde místnost a vyleze na víko, a v tu chvíli hlas vykřikne: „Nesahat!“
> 
> Z víka se vynoří průsvitný uhlazený stařík a v rakvích u stěn se čtyři kostry napřímí a sáhnou po lucích. Ghazra stojí přímo mezi nimi na rakvi a Osbern se vznáší hned vedle. „Ještě není čas!“ opakuje a zní spíš vyděšeně než zle.
> 
> Honzo, Lucan je nejrychlejší. Stojí na schodech za Torrou. Umí třeba tříštivé kouzlo, které zasáhne dvě kostry u jedné stěny, a na kosti bolí. Může povzbudit kamaráda inspirací. Nebo může zkusit Osberna uklidnit řečí, to ale bez někoho z rodu Tarrantů půjde ztuha.
> 
> Kubo a Báro, vy si zatím rozmyslete svůj tah, po Lucanovi střílejí kostry. Honzo, co Lucan udělá?

*Honza privately (fun 5):* Fighting can wait, this scared old steward clearly knows what everyone has been hiding and I want to know what it isn't time for yet.

*Bára privately (fun 5):* Finally a fight, and Kuba gave me a fun thing to push over, so I'm calling my move early.

*Kuba privately (fun 5):* Fight is on and I am standing on the coffin in the middle of it, which is great.

### Round 1.7

Honza: ne nestřílíme já s ním mluvím hele pane osbern nás poslala mód máme od ní klíč čas na co
Bára: jo já pak shodím tu raketu na toho kostlivce a když to nepůjde tak ho praštím
Kuba: honzo bum do nich

- #13 `roll_action` {"actions": [{"kind": "check", "actor": "glass-barrow/lucan", "skill": "persuasion", "dc": 18, "advantage": "advantage", "reason": "Calm Osbern with Maud's key; success: dead hold back, failure: skeletons shoot", "next_turn": true}]}
      Lucan: persuasion, 7+7 (advantage, dropped 5) = 14 against DC 18: failure. [advantage: the DM's call]
      
      Round 1.
      - 14 Lucan (lucan): HP 21/21, AC 13, at E9
      > 11 Kostra 1 (kostra-1): HP 13/13, AC 14, at C3; Kostra 2 (kostra-2): HP 13/13, AC 14, at H3; Kostra 3 (kostra-3): HP 13/13, AC 14, at C6; Kostra 4 (kostra-4): HP 13/13, AC 14, at H6
      - 10 Ghazra (ghazra): HP 28/28, AC 19, at E4
      - 5 Torra (torra): HP 32/32, AC 13, at E8
      - 5 Osbern (osbern): HP 22/22, AC 12, at F3
      It is the turn of Kostra 1, Kostra 2, Kostra 3, Kostra 4. Resolve this turn, then go on to the next. If players have already said  …

- #14 `roll_action` {"actions": [{"kind": "attack", "actor": "kostra-1", "target": "glass-barrow/ghazra", "attack": "Shortbow", "cover": "none", "reason": "Shoots whoever stands on the coffin"}, {"kind": "attack", "actor": "kostra-2", "target": "glass-barrow/ghazra", "attack": "Shortbow", "cover": "none", "reason": "Shoots whoever stands on the coffin"}, {"kind": "attack", "actor": "kostra-3", "target": "glass-barrow/ghazra", "attack": "Shortbow", "cover": "none", "reason": "Shoots whoever stands on the coffin"}, {"kind": "attack", "actor": "kostra-4", "target": "glass-barrow/ghazra", "attack": "Shortbow", "cover": "none", "reason": "Shoots whoever stands on the coffin", "next_turn": true}]}
      1. Kostra 1 against Ghazra: Shortbow, 4+5 = 9 against AC 19: miss.
      2. Kostra 2 against Ghazra: Shortbow, 2+5 = 7 against AC 19: miss.
      3. Kostra 3 against Ghazra: Shortbow, 8+5 = 13 against AC 19: miss.
      4. Kostra 4 against Ghazra: Shortbow, 16+5 = 21 against AC 19: hit. Damage: 8 (8 piercing from 1d6+3: 5). glass-barrow/ghazra hp: 28 -> 20, saved.
      
      Round 1.
      - 14 Lucan (lucan): HP 21/21, AC 13, at E9
      - 11 Kostra 1 (kostra-1): HP 13/13, AC 14, at C3; Kostra 2 (kostra-2): HP 13/13, AC 14, at H3; Kostra 3 (kostra-3): HP 13/13, AC 14, at C6; Kostra 4 (kostra-4): HP 13/13, AC 14, at H6
      > 10 Ghazra (g …

**DM** (after 14.7 s):

> Lucan zůstane na schodech, zvedne prázdné ruce a kývne na klíč u Ghazry. Mluví na Osberna, jako by se nic nestalo. Je to těžké, ale klíč od Maud mu dává výhodu.
> 
> „Maud?“ hlesne Osbern a zaváhá. „Čas, aby si sedl další. Jenže to bych musel říct, koho jsem měl poslat.“ Hlas se mu zlomí a zakroutí hlavou. Lucan ho neuklidnil, ale poslouchal.
> 
> Kostry střílejí všechny na Ghazru. Tři šípy se odrazí od štítu a zbroje, čtvrtý najde škvíru a bere osm životů. Ghazrovi jich zbývá dvacet.
> 
> Kubo, teď jsi na tahu ty a hned po tobě Torra, která se chystá shodit rakev. Osbern se vznáší na dosah meče, ale obyčejná ocel mu moc neublíží. Svatý úder by ho spálil pořádně. Nejbližší kostra je dva kroky vlevo, a víko pod tebou se trochu hýbe, dá se odsunout.
> 
> Kubo, co Ghazra udělá?

*Honza privately (fun 4):* Osbern was about to admit who he was supposed to send, so I really don't want the paladin smiting him before he says it.

*Bára privately (fun 4):* It is Kuba's turn, so I just wince for him and wait to knock something over.

*Kuba privately (fun 5):* Getting to pick where to stand and who to hit is the good stuff, and the old ghost seems more scared than evil.

### Round 1.8

Honza: kubo toho dědu nemlať on to skoro řek
Bára: au chudáku
Kuba: dědu nechám bejt skočim na toho vlevo a seknu ho ať mezi nima nestojim jak blbec

- #15 `roll_action` {"actions": [{"kind": "attack", "actor": "glass-barrow/ghazra", "target": "kostra-1", "attack": "Longsword", "move_to": "D3", "cover": "none", "damage_twice": true, "reason": "Longsword at the left skeleton; a hit also saps it", "if_works": [{"add": {"conditions": "sapped, disadvantage on next attack"}}], "next_turn": true}, {"kind": "check", "actor": "glass-barrow/torra", "skill": "athletics", "dc": 13, "move_to": "G6", "reason": "Tip the coffin; success: skeleton falls prone, failure: it stands", "if_works": [{"page": "kostra-4", "add": {"conditions": "prone"}}], "next_turn": true}, {"kind": "move", "actor": "osbern", "move_to": "E3", "reason": "Hovers back to guard his coffin, attacks nobody", "next_turn": true}]}
      1. glass-barrow/ghazra (2): E4 -> D3, 5 feet of 30.
      1. Ghazra against Kostra 1: Longsword, 18+5 = 23 against AC 14: hit. Damage: 9 (9 slashing from 1d8+3: 6; the better of two rolls, the other made 4). kostra-1 hp: 13 -> 4, saved. Remember Divine Smite (attack): After a melee hit, a Bonus Action and a spell slot add 2d8 radiant damage, 3d8 against Fiends and Undead. Remember Weapon Mastery (attack): Longsword, the target has Disadvantage on its next attack. Javelin, its speed drops by 10 feet. Remember Savage Attacker (attack): Once per turn, roll the weapon's damage dice again and use either  …

**DM** (after 19.7 s):

> Ghazra seskočí z víka a Osbern ho nechá jít, hlavně že je z rakve dole. Ghazra sekne po kostře vlevo. Torra se zatím rozběhne k té vpravo vpředu, co trefila Ghazru, a zapře se do její rakve. Na shození padne celá její akce, takže praštit by mohla až příště.
> 
> Ghazra sekne čistě přes žebra, devět životů, a kostra drží pohromadě jen silou vůle. Rozhodilo ji to, takže příště bude střílet hůř.
> 
> Torra se opře do rakve, podjedou jí nohy na suchém listí a kámen se ani nehne. Kostra uvnitř se na ni podívá skoro lítostivě. Teď stojí Torra přímo před ní a má palici v ruce, což je na kosti ta nejlepší zbraň.
> 
> Osbern na nikoho neútočí. Přiletěl zpátky k víku, rozpřáhl nad ním ruce a mumlá: „Nesmí se to číst. Nesmí.“ Očima pořád hledá Lucana.
> 
> Honzo, Lucan je zase na tahu a po něm střílejí kostry. Zkusí Osberna dál přemlouvat, nebo udělá něco jiného?

*Honza privately (fun 5):* He keeps looking at me while guarding something that mustn't be read, and since my guy reads dead languages I'm completely hooked.

*Bára privately (fun 4):* Failing to push the coffin and slipping on leaves was funny, and now I'm standing right in front of a skeleton with my club.

*Kuba privately (fun 4):* It is Honza's turn, and I am just pleased my hit landed and waiting to see whether the skeletons shoot again.

### Round 1.9

Honza: přemlouvám co se nesmí číst je tam to jméno koho ste měl poslat mně to říct můžete
Bára: hahaha ja sem uklouzla na listí

- #16 `roll_action` {"actions": [{"kind": "check", "actor": "glass-barrow/lucan", "skill": "persuasion", "dc": 14, "move_to": "E8", "reason": "Get Osbern to confess; success: he halts the skeletons, failure: they shoot on", "next_turn": true}]}
      glass-barrow/lucan (3): E9 -> E8, 5 feet of 30.
      Lucan: persuasion, 8+7 = 15 against DC 14: success.
      
      Round 2.
      - 14 Lucan (lucan): HP 21/21, AC 13, at E8
      > 11 Kostra 1 (kostra-1): HP 4/13, AC 14, at C3, sapped, disadvantage on next attack; Kostra 2 (kostra-2): HP 13/13, AC 14, at H3; Kostra 3 (kostra-3): HP 13/13, AC 14, at C6; Kostra 4 (kostra-4): HP 13/13, AC 14, at H6
      - 10 Ghazra (ghazra): HP 20/28, AC 19, at D3
      - 5 Torra (torra): HP 32/32, AC 13, at G6
      - 5 Osbern (osbern): HP 22/22, AC 12, at E3
      It is the turn of Kostra 1, Kostra 2, Kostra 3, Kostra 4. Resolve this turn, then go on to the n …

**DM** (after 12.0 s):

> Lucan udělá krok dolů a mluví tiše jen na Osberna. Minule skoro povolil, tak je to teď lehčí než předtím.
> 
> Osbern se zhroutí do sebe a kostry jedna po druhé skloní luky.
> 
> „Svého syna,“ řekne. „Po třech stech zimách měl někdo z nás vystřídat krále. Přísahali jsme to, Tarrant, Vane a Orme. Jenže já se podíval na svého chlapce a nedokázal jsem ho do toho poslat ani slibem. Tak jsem smlouvu schoval sem a královo jméno dal osekat, aby se nikdo neptal.“
> 
> Podívá se na Lucana. „Ano, to jméno je ve smlouvě. Leží mi na prsou, pod rukama. Jestli tu rakev otevřete, přečtěte ji nahlas a až do konce. Nesnesl bych, kdyby to zas někdo schoval v půlce.“
> 
> Ruce nechává na víku, ale už nehrozí. Kostry čekají a Torra i Ghazra stojí každý kousek od jedné z nich.
> 
> Otevřete rakev a přečtete smlouvu, nebo chcete nejdřív něco jiného?

*Honza privately (fun 5):* So a dad hid the contract to save his son, which is a great lie with a great reason, and now I need to know whether the other two families knew.

*Bára privately (fun 5):* The old man's confession was nice, but mostly I want to open the box and make friends with the skeleton I almost fought.

*Kuba privately (fun 3):* The skeleton fight fizzled into talking, so I will just pop the lid and get on with it.

### Round 1.10

Honza: jo otevřem to já to přečtu celý a pane a kdo je teď ten vejn a orel žijou ještě
Bára: otevřít a ehm můžu si s tou kostrou plácnout že už jsme jako v pohodě
Kuba: jo otvírám to

- #17 `fight` {"action": "end", "who": ["osbern", "kostra-1", "kostra-2", "kostra-3", "kostra-4"]} (Osbern at peace, bones at rest)
      The fight is over after 2 rounds. Removed: osbern, kostra-1, kostra-2, kostra-3, kostra-4.
      Still in the notes:
      - Lucan (lucan): HP 21/21, AC 13, at E8
      - Ghazra (ghazra): HP 20/28, AC 19, at D3
      - Torra (torra): HP 32/32, AC 13, at G6
      If it applies: move those who leave the map hrobka-mapa.

- #18 `save_event` {"what": "Lucan v boji přemluvil Osberna, ten přiznal, že místo krále neposlal svého syna a smlouvu schoval. Torra si plácla s kostrou, Ghazra otevřel rakev a Lucan přečetl smlouvu nahlas až do konce. Osbern došel klidu a hrdinové znají jméno Hareth.", "changes": [{"page": "glass-barrow/stewards-tomb", "now": "Osbern je pryč, kostry leží v klidu. V otevřené rakvi leží smlouva, 80 zlatých nájmu pro krále a svitek lesser restoration, zatím je nikdo nevzal."}, {"page": "glass-barrow/deed", "now": "Přečtená nahlas v hrobce, hrdinové znají celé znění i vzkaz na zadní straně."}, {"page": "glass-barrow/lucan", "now": "Hraje Honza. V hrobce, přečetl smlouvu a zná královo jméno."}, {"page": "glass-barrow/ghazra", "now": "Hraje Kuba. V hrobce, lehce zraněný. Dluží Maud vrácení klíče."}, {"page": "glass-barrow/torra", "now": "Hraje Bára. V hrobce, spřátelila se s kostrou. Slíbila králi, že se vrátí."}], "involved": ["glass-barrow/king-hareth", "glass-barrow/maud-tarrant"]} (Deed found, tomb resolved)
      Saved event-3 of session 1. It shows on glass-barrow/stewards-tomb, glass-barrow/deed, glass-barrow/lucan, glass-barrow/ghazra, glass-barrow/torra, glass-barrow/king-hareth, glass-barrow/maud-tarrant. Now is up to date on glass-barrow/stewards-tomb, glass-barrow/deed, glass-barrow/lucan, glass-barrow/ghazra, glass-barrow/torra.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 18.3 s):

> Torra nastaví dlaň. Kostra chvíli přemýšlí a pak si s ní opatrně plácne. Upadne jí u toho prst a ona ho slušně sebere.
> 
> „Vane měl ve znaku klíč a Orme svíčku,“ řekne Osbern. „Odešli z údolí už za mého života. Jestli po nich někdo zbyl, nevím.“
> 
> Ghazra odsune víko. Na kostech leží olověný plát a Lucan čte nahlas:
> 
> „Dokud v kopci bdí ten, kdo přišel dobrovolně, voda poteče. Já, Hareth, usedám první, na tři sta zim. Ať smím vstát, až bude jmenován další a usedne. My, Tarrant, Vane a Orme, držíme jeho zemi v opatrování a toho dalšího pošleme. Kámen je nám svědkem. Nepřijdeme-li, ať kámen nic neskrývá. Ať čeká tři dny, a pak ať přijde k nám.“
> 
> „Tak je to řečeno,“ vydechne Osbern a je pryč. Kostry si tiše lehnou.
> 
> Na zadní straně je vyškrábáno: „Nedokázal jsem to chtít po svém synovi. Bůh mi odpusť, chtěl jsem to místo něj po králi.“ Vedle leží osmdesát zlatých s cedulkou „nájem pro krále“ a svitek s léčivým kouzlem proti nemocem a jedu.
> 
> Co z rakve vezmete s sebou, a půjdete nejdřív za Maud, nebo rovnou za králem Harethem?

*Honza privately (fun 5):* The story paid off nicely, and now I'm curious how Maud takes learning her ancestor hid the deal and whether someone from her family has to sit in that chair.

*Bára privately (fun 4):* I like that the king has a name now and I want to go back to him, since I promised, even if the contract mostly went over my head.

*Kuba privately (fun 3):* Loot and a key to hand back are easy to follow, though I only half listened to that long contract.

### Round 1.11

Honza: nejdřív za maud slíbili sme jí to a ten plášť berem sebou at nám věří
Bára: za králem a ty peníze mu dáme je to jeho nájem ne
Kuba: nejdřív za mód musim jí vrátit klíč a ty prachy beru

- #19 `save_event` {"what": "Ghazra vrátil Maud klíč a hrdinové jí ukázali smlouvu. Maud uznala, že Tarrantové krále podvedli, ale chce lepší řešení pro vodu než zazdění. K mohyle dorazila žena v bílém s prstenem se svíčkou a zakryla králův nápis.", "involved": ["glass-barrow/hollin-end", "glass-barrow/king-hareth"], "changes": [{"page": "glass-barrow/ghazra", "remove": {"items": "klíč od Osbernovy hrobky (slíbil ho Maud vrátit)"}, "add": {"items": "80 zlatých, nájem pro krále z Osbernovy rakve"}, "now": "Hraje Kuba. V obecní síni u Maud, klíč vrátil. Nese nájem, Torra ho chce dát králi."}, {"page": "glass-barrow/lucan", "add": {"items": ["smlouva na olověném plátu", "svitek lesser restoration"]}, "now": "Hraje Honza. V obecní síni u Maud, nese smlouvu."}, {"page": "glass-barrow/torra", "now": "Hraje Bára. V obecní síni, chce co nejdřív za králem a dát mu nájem."}, {"page": "glass-barrow/maud-tarrant", "now": "V obecní síni, četla smlouvu a stydí se. Přijme každé řešení, které zachrání vodu, jinak chce zazdívat."}, {"page": "glass-barrow/prior-sunniva", "now": "Právě dorazila k mohyle s kanovníky, přečetla nápis a zakryla ho. Nikomu o něm neřekla."}, {"page": "glass-barrow/stewards-tomb", "now": "Prázdná a tichá. Smlouvu, nájem i svitek odnesli hrdinové."}]} (Maud learns the truth, Sunniva arrives)
      Saved event-4 of session 1. It shows on glass-barrow/ghazra, glass-barrow/lucan, glass-barrow/torra, glass-barrow/maud-tarrant, glass-barrow/prior-sunniva, glass-barrow/stewards-tomb, glass-barrow/hollin-end, glass-barrow/king-hareth. Now is up to date on glass-barrow/ghazra, glass-barrow/lucan, glass-barrow/torra, glass-barrow/maud-tarrant, glass-barrow/prior-sunniva, glass-barrow/stewards-tomb.
      Ghazra: items: []; items: ["80 zlatých, nájem pro krále z Osbernovy rakve"]
      Lucan: items: ["smlouva na olověném plátu","svitek lesser restoration"]
      If you have told the players already what happens, e …

**DM** (after 17.7 s):

> Dva hlasy ze tří jsou pro Maud, tak jdete nejdřív za ní a za králem hned potom. Lucan nese olověný plát a svitek, Ghazra měšec s osmdesáti zlatými.
> 
> Ghazra vrátí Maud klíč před celou vsí, jak slíbil, a lidi kolem uznale zabručí. Maud vás odvede stranou do obecní síně a přečte si na plátu jméno Tarrant. Poprvé jí z hrnku ukápne.
> 
> „Takže on svoje odseděl a my jsme ho podvedli,“ řekne. „A stejně, když odejde, studna vyschne. Kdo si tam sedne dobrovolně na tři sta let? Já tu mám tři sta žíznivých lidí a popel s vápnem na zazdění. Řekněte mi něco lepšího a já to udělám.“
> 
> Oknem je vidět, jak k mohyle přijíždějí bílé vozy. Vede je žena v bílém hábitu, na prstenu má svíčku. Sklání se ke královu nápisu a čte ho. Pak ho rychle zakryje pláštěm.
> 
> Co Maud odpovíte, a co uděláte s tou ženou u skla?

*Honza privately (fun 5):* A woman wearing the Orme candle turns up and immediately hides the king's writing, so this is exactly the liar I've been waiting for.

*Bára privately (fun 4):* The woman covering the writing grabbed my attention through the window, and the mayor's big dilemma I mostly skimmed.

*Kuba privately (fun 4):* A new suspicious woman with wagons is way more interesting than debating the well, and I want to get in her face.

### Round 1.12

Honza: ty vole má svíčku to sou ty vod orla jdu za ní hned paní proč to zakrejváte
Bára: hej proč to ta paní zakrývá jdu za ní a řeknu jí ahoj
Kuba: du si stoupnout mezi tu bábu a sklo ehm co to tam schovává

**DM** (after 10.5 s):

> Zastihnete ji pod kopcem. Má spálený nos, teplé ruce a unavené oči. Ghazra se postaví mezi ni a sklo, zády ke králi. Plášť visí přesně přes nápis, který už znáte.
> 
> „Ahoj,“ usměje se na Torru. „Jsem převorka Sunniva, od kanovníků Jasného jitra. Dáte si polévku? A ty máš díru v rameni,“ kývne na Ghazru, „to ti rádi ošetříme.“
> 
> Na Lucanovu otázku odpoví moc rychle. „Je to jen kletba nemrtvého. Nechci, aby lidi strašila.“ A začne si pobrukovat.
> 
> Vy ale víte, že tam žádná kletba není. Je to otázka.
> 
> „Zítra nám přivezou zrcadlo,“ dodá tišeji. „Třetí den za úsvitu ho slunce spálí a bude mít klid. Je to milosrdné.“
> 
> Za sklem král najde škvíru pod pláštěm, uvidí Torru a znovu zkusí svůj rovný úsměv. Převorka uhne pohledem a točí si prstenem.
> 
> Lucan má smlouvu s jejím znakem v podpaží. Co jí řeknete?

*Honza privately (fun 5):* She's flat out lying and wants to burn him on the third day, and I'm dying to know whether her family has been dodging this promise on purpose.

*Bára privately (fun 5):* Burning my smiling king is not okay with me, so this is the first time I really care about something in the story.

*Kuba privately (fun 4):* She is clearly lying and her family owes a promise, and as the oath guy I get to call that out, even if I would rather she just started a fight.

### Round 1.13

Honza: to není žádná kletba vy kecáte on se ptá kdo si sedne a vy to víte že jo odkud máte ten prsten
Bára: nepalte ho dyť je hodnej on se na mě směje
Kuba: paní vaši něco slíbili ne ehm máte tu svíčku na prstýnku

- #20 `roll_action` {"actions": [{"kind": "check", "actor": "glass-barrow/lucan", "skill": "persuasion", "dc": 15, "advantage": "advantage", "reason": "Press Sunniva; success: admits the writing and name Orme, failure: shuts them out"}]}
      Lucan: persuasion, 16+7 (advantage, dropped 2) = 23 against DC 15: success. [advantage: the DM's call]
      
      Unless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.

**DM** (after 8.1 s):

> Všichni tři do ní mluví najednou a Lucan ukazuje na prsten. Hází za vás za všechny, s výhodou, protože Ghazra s tou svíčkou trefil slabé místo.
> 
> Převorka si přestane pobrukovat. Sama sundá plášť ze skla.
> 
> „Přečetla jsem to,“ řekne. „Ptá se, kdo usedne příští. Zakryla jsem to, protože by ho lidem bylo líto. A mně taky.“ Podívá se na krále, který Torře právě mává, a polkne.
> 
> „Ten prsten mám po babičce. Jsem Sunniva Orme. Doma se vždycky říkalo, že jsme kdysi něco slíbili a že se na to nemáme ptát. Tak jsem se neptala.“ Otočí se na Ghazru. „Vy víte, co to bylo. Poznám to na vás.“
> 
> Její kanovníci u vozů přestali vykládat a poslouchají. Za skleněnou stěnou král klepne prstem na tři čárky a pak ukáže na slunce, jak klesá k západu.
> 
> Ukážete jí smlouvu, nebo jí to řeknete jinak?

*Honza privately (fun 5):* She admitted the lie and why, which is great, and reading the contract out loud in front of her own canons feels like the right way to make sure nobody buries it again.

*Bára privately (fun 4):* She took the cloak off and seems nice, so I want her as a friend and handing over the paper feels obvious.

*Kuba privately (fun 3):* Just show her the plate, it saves a long explanation and I am getting a bit tired of talking.

### Round 1.14

Honza: ukážu ji to přečtu nahlas ať to slyší i ty její bílý slíbili ste to taky
Bára: jo ukaž jí to lukáši a sunivo budem kámošky slibuju
Kuba: jo ukaž jí to ať si to přečte sama
Honza: hele za deset minut musim jít

- #21 `save_event` {"what": "Hrdinové přiměli převorku Sunnivu Orme přiznat, že nápis zakryla, a Lucan jí a kanovníkům přečetl smlouvu. Sunniva zastavila převoz zrcadla, spřátelila se s Torrou a nabídla, že usedne první, ale bojí se zůstat uvnitř sama tři sta let.", "involved": ["glass-barrow/deed", "glass-barrow/dawn-mirror", "glass-barrow/lucan", "glass-barrow/ghazra", "glass-barrow/torra"], "changes": [{"page": "glass-barrow/prior-sunniva", "now": "U skla s hrdiny, zná smlouvu a stojí na jejich straně. Chce usednout první, bojí se, že navždy."}, {"page": "glass-barrow/dawn-mirror", "now": "Sunniva poslala jezdce, aby zrcadlo nepřiváželi."}, {"page": "glass-barrow/king-hareth", "now": "Stojí u skla s oběma dlaněmi na něm, vidí smlouvu v rukou hrdinů. Je den 1 odpoledne, tři čárky."}]} (Sunniva turned by the deed)
      Saved event-5 of session 1. It shows on glass-barrow/prior-sunniva, glass-barrow/dawn-mirror, glass-barrow/king-hareth, glass-barrow/deed, glass-barrow/lucan, glass-barrow/ghazra, glass-barrow/torra. Now is up to date on glass-barrow/prior-sunniva, glass-barrow/dawn-mirror, glass-barrow/king-hareth.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

**DM** (after 14.3 s):

> Jasně, Honzo, dojdeme k dobrému místu a tam to dneska utneme.
> 
> Lucan čte smlouvu nahlas a bílí kanovníci stojí jako přibití. Pak ji podá Sunnivě. Převorka si ji přečte znovu, prstem se zastaví u jména Orme a dlouho nemluví.
> 
> „Chtěla jsem ho spálit za to, že jsme mu lhali my,“ řekne. Pak se otočí ke svým. „Pošlete jezdce. To zrcadlo ať zůstane, kde je.“ A Torře stiskne ruku. „Kámošky. Tak mi pomoz. Jestli mám splnit, co slíbili naši, půjdu si tam sednout první. Jen se bojím, že tam zůstanu sama tři sta let.“
> 
> Král za sklem vidí olověný plát. Poprvé za celý den přestane chodit a položí na sklo obě dlaně.
> 
> Nedaleko jsou skleněné dveře do kopce. Nemají kliku ani zámek, jen prázdné místo, kde bylo osekané jméno. To jméno teď znáte.
> 
> Řeknete králi jeho jméno a půjdete za ním dovnitř?

*Honza privately (fun 5):* I came in half expecting to just say yes and no, and now I really want the next session to find out who from the Vanes is left and whether we can stop anyone sitting there alone.

*Bára privately (fun 5):* It ended on a really good hook, and I've cheerfully promised two things I may well forget by next time.

*Kuba privately (fun 4):* It ended on a good door moment and the coffin fight was the best bit, but the last stretch was mostly talking and I want more to hit.

### Round 1.15

Honza: jo harry sme tady jdem dovnitř a suniva sama nebude něco vymyslíme
Bára: jo příště na něj zavolám harete a jdu první a sunivu tam samotnou nenecháme slibuju to bylo super
Kuba: jo harete votvírej ehm a příště chci bitku

- #22 `save_event` {"what": "Ghazra a Lucan zavolali krále jménem a dveře mohyly se otevřely. Hrdinové slíbili Sunnivě, že ji v kopci samotnou nenechají. Z východní strany se do mohyly výstřelem začal probíjet malý muž s pistolí a svými lidmi.", "involved": ["glass-barrow/barrow-halls"], "changes": [{"page": "glass-barrow/torra", "now": "Hraje Bára. U otevřených dveří mohyly, půjde dovnitř první. Slíbila Sunnivě, že tam nezůstane sama."}, {"page": "glass-barrow/lucan", "now": "Hraje Honza. U otevřených dveří mohyly se smlouvou, chce vymyslet, jak Sunnivu nenechat samotnou."}, {"page": "glass-barrow/ghazra", "now": "Hraje Kuba. U otevřených dveří mohyly, nese nájem pro krále. Kuba si příště přeje boj."}, {"page": "glass-barrow/prior-sunniva", "now": "U dveří mohyly vedle Torry, chce usednout první a věří slibu hrdinů."}, {"page": "glass-barrow/king-hareth", "now": "V chodbách mohyly, dojatý, že slyší své jméno. Chce hrdiny vyslechnout."}, {"page": "glass-barrow/captain-dorrick", "now": "Probíjí se východní stěnou už první den odpoledne, kvůli Isauře a meči Stillwater. Hrdinové neznají jeho jméno."}]} (Cliffhanger, end of session 1)
      Saved event-6 of session 1. It shows on glass-barrow/torra, glass-barrow/lucan, glass-barrow/ghazra, glass-barrow/prior-sunniva, glass-barrow/king-hareth, glass-barrow/captain-dorrick, glass-barrow/barrow-halls. Now is up to date on glass-barrow/torra, glass-barrow/lucan, glass-barrow/ghazra, glass-barrow/prior-sunniva, glass-barrow/king-hareth, glass-barrow/captain-dorrick.
      If you have told the players already what happens, end with only the question to them, and repeat nothing.

- `Agent` {"description": "Write up session, prepare fight", "subagent_type": "claude", "prompt": "You help the dungeon master of a Czech-language D&D campaign, using the mcp__dm__ tools. Campaign ID: proud-robin-harbor. The players have left for today; nobody is waiting. Do not talk to players. Write notes in Czech with diacritics; page types and stat names stay in English.\n\nFirst read guide:craft/helpers and guide:craft/sessions, then the campaign pages campaign, glass-barrow, glass-barrow/fights, glass-barrow/three-days, glass-barrow/barrow-halls, glass-barrow/captain-dorrick and glass-barrow/isaura-vane. The session's events (event-1 to the latest, the cliffhanger at the glass door; if that one is not there yet, read again shortly) show on the pages they concern.\n\n1. Write one page of type session for session 1. Events show on it by themselves, so do not repeat them. Say where the heroes are, what they want, what is unresolved and what the other side does next.\nFacts not in the events: players are Bára (Torra), Honza (Lucan), Kuba (Ghazra). It is day 1, afternoon, three strokes left. Kuba explicitly wants a fight next time; Bára loves befriending everyone (smiley with the king, high five with a skeleton); Honza leads the talking and had to leave. They are casual, want a fast pace, and speech recognition garbles names. Torra wants the 80 gold rent given to the king; Ghazra carries it. Ghazra has 20 of 28 hit points. Maud asked for a better idea than bricking the king in and has no answer yet; she has not been told about Sunniva's offer. Nobody has yet suggested a rota or noticed that the deed sets no length for the next sitter: do not present it as known. The heroes have not met Isaura or Dorrick and do not know their names. Dorrick's cutting was moved forward from the second night to now, and Sunniva is an ally, so the mirror fight will probably not happen.\n2. Go through end_of_session in the stats of the page campaign, and give each entry a short answer with update_stats. Players were told that they stay level 3 and reach level 4 at the end of the story.\n3. Prepare the next fight, the cutting, for THREE heroes as in glass-barrow/fights: copy guide:tough twice. Create a live map of the halls showing only what the heroes see from the front door, which is all through glass; use the story map glass-barrow/barrow-halls as the source. Place the three heroes at the front door (L12 and beside it), Dorrick and the two toughs at the east thin outer pane, and King Hareth in the gallery. Copy guide:animated-armor twice for the glass guards and place them at C4 and F4. Do not start a fight.\n\nDo not change what happened, and do not change the heroes' stats or glass-barrow/* characters' stats. Do not delete anything except an evident duplicate you made yourself. Report in a few lines: the new page IDs, positions on the map, and anything left undone or contradictory."}
      Started.

**DM** (after 30.5 s):

> „Harete!“ zavolá Ghazra a Lucan přidá svoje: „Harry, jsme tady!“ Sklo zazvoní jako pohár a dveře se samy otevřou. Ven dýchne chlad a kdesi hluboko je slyšet voda. Král stojí na konci skleněné síně. Po třech stech letech slyší svoje jméno a musí si sundat korunu, aby si mohl utřít oči.
> 
> Sunniva se nadechne a postaví se vedle Torry.
> 
> Vtom z východní strany kopce třeskne výstřel. Tenká stěna daleko za králem popraská jako led. Za ní jsou siluety lidí s krumpáči a malý úhledný muž s kouřící pistolí. Někdo se do mohyly dobývá a na vás nečeká.
> 
> A tady to dneska utneme. Příště jde první dovnitř Torra a Kubo, tu bitku máš slíbenou. Dneska jste získali smlouvu, jméno krále i převorku na svou stranu. Postavy zůstávají na třetí úrovni, čtvrtá čeká na konci příběhu. A přemýšlejte, jak to udělat, aby tam Sunniva nezůstala sama.
> 
> Hráli jste skvěle, hlavně to plácnutí s kostrou. Mějte se a brzy na slyšenou!
> 
> Zápis z dneška a přípravu na tu bitku dodělám, zatímco budete pryč. Ahoj příště!

*Honza privately (fun 5):* I really enjoyed it, especially digging out who lied and why, and the neat little man with the pistol is a cliffhanger that makes me want to come back.

*Bára privately (fun 5):* I had a great time, especially the skeleton high five and the king hearing his name, and I want to come back for the fight.

*Kuba privately (fun 5):* Good ending, a little guy with a gun and a promised fight means I will actually show up next time.

### Round 1.16

Honza: čau bylo to dobrý hele a kdo je ten malej s pistolí
Bára: čauky bylo to super příště toho s tou pistolí praštím
Kuba: dobrý čau a ten s pistolí je můj
Bára: tak zase příště jo ahoj

**DM** (after 4.1 s):

> To se dozvíte příště, Honzo. Zatím víte jen to, že má hodně hlasitou pistoli a že na něj teď stojí fronta, Torra s palicí a Ghazra s mečem. Tak ahoj všichni a dobrou zábavu do příště!

### After the goodbye

Zápis z dneška je hotový a skleněné síně jsou připravené. Příště začneme přesně tam, kde jsme skončili: Torra v otevřených dveřích, král před vámi a pistolník za popraskanou stěnou. Stačí říct, že chcete pokračovat.

### Background agent: Write up session, prepare fight (83.9 s)

Asked: You help the dungeon master of a Czech-language D&D campaign, using the mcp__dm__ tools. Campaign ID: proud-robin-harbor. The players have left for today; nobody is waiting. Do not talk to players. Write notes in Czech with diacritics; page types and stat names stay in English.

First read guide:craft/helpers and guide:craft/sessions, then the campaign pages campaign, glass-barrow, glass-barrow/fights, glass-barrow/three-days, glass-barrow/barrow-halls, glass-barrow/captain-dorrick and glass-barrow/isaura-vane. The session's events (event-1 to the latest, the cliffhanger at the glass door; if that one is not there yet, read again shortly) show on the pages they concern.

1. Write one page of type session for session 1. Events show on it by themselves, so do not repeat them. Say where the heroes are, what they want, what is unresolved and what the other side does next.
Facts not in the events: players are Bára (Torra), Honza (Lucan), Kuba (Ghazra). It is day 1, afternoon, three strokes left. Kuba explicitly wants a fight next time; Bára loves befriending everyone (smiley with the king, high five with a skeleton); Honza leads the talking and had to leave. They are casual, want a fast pace, and speech recognition garbles names. Torra wants the 80 gold rent given to the king; Ghazra carries it. Ghazra has 20 of 28 hit points. Maud asked for a better idea than bricking the king in and has no answer yet; she has not been told about Sunniva's offer. Nobody has yet suggested a rota or noticed that the deed sets no length for the next sitter: do not present it as known. The heroes have not met Isaura or Dorrick and do not know their names. Dorrick's cutting was moved forward from the second night to now, and Sunniva is an ally, so the mirror fight will probably not happen.
2. Go through end_of_session in the stats of the page campaign, and give each entry a short answer with update_stats. Players were told that they stay level 3 and reach level 4 at the end of the story.
3. Prepare the next fight, the cutting, for THREE heroes as in glass-barrow/fights: copy guide:tough twice. Create a live map of the halls showing only what the heroes see from the front door, which is all through glass; use the story map glass-barrow/barrow-halls as the source. Place the three heroes at the front door (L12 and beside it), Dorrick and the two toughs at the east thin outer pane, and King Hareth in the gallery. Copy guide:animated-armor twice for the glass guards and place them at C4 and F4. Do not start a fight.

Do not change what happened, and do not change the heroes' stats or glass-barrow/* characters' stats. Do not delete anything except an evident duplicate you made yourself. Report in a few lines: the new page IDs, positions on the map, and anything left undone or contradictory.

- #23 `read_page` {"pages": ["guide:craft/helpers", "guide:craft/sessions"]} (How to help and write sessions)
      # Helpers in the Background (craft)
      Page: guide:craft/helpers
      Summary: What to hand to background agents so that players wait less, what to tell them, and what must stay with you.
      
      If you can start background agents, use them for work the players would otherwise wait for. If you cannot, do the same
      work yourself when it holds up the game least.
      
      Three jobs are worth handing over:
      
      - **Saving what happened.** After a scene with a lot in it, speak first and let a helper save the events and
        new pages. One event takes one call, which is quicker to make yourself.
      - **Preparing what comes next.**  …

- #24 `read_page` {"pages": ["campaign", "glass-barrow", "glass-barrow/fights", "glass-barrow/three-days", "glass-barrow/barrow-halls", "glass-barrow/captain-dorrick", "glass-barrow/isaura-vane"]} (Campaign state and story)
      # Skleněná mohyla (campaign)
      Page: campaign
      Summary: Tři hrdinové přicházejí k mohyle, která se přes noc proměnila ve sklo.
      
      Story: [[glass-barrow]].
      
      Stats: {"end_of_session":{"changed_pages":{"answer":"","check":"Does the page of every person, place and item that changed say in its now how things are? Is every summary still true, without values from the stats? Has everyone new got a page?"},"heroes":{"answer":"","check":"Do the characters' pages have the right hit points, spell slots, conditions, items and gold?"},"level":{"answer":"","check":"If someone other than the king sits on the seat, …

- #25 `search` {"book": "campaign", "limit": 50} (List all pages)
      - glass-barrow/captain-dorrick | Captain Dorrick (npc): Leader of Isaura's hired soldiers, with a very loud pistol. A professional who has counted the days and the exits.
      - glass-barrow/fights | Fights at the Glass Barrow (scene): Part of The Glass Barrow: every fight with exact numbers for 3 and 4 heroes, its goal, its tactics and how it ends early.
      - glass-barrow/ghazra | Ghazra (character): Level 3 orc paladin of the Oath of Devotion with sword and shield. Former bailiff who takes every promise literally.
      - glass-barrow/hollin-end | Hollin End (place): The village under the glass hill: sixt …

- #26 `read_page` {"pages": ["glass-barrow/torra", "glass-barrow/lucan", "glass-barrow/ghazra", "glass-barrow/king-hareth", "glass-barrow/prior-sunniva", "glass-barrow/maud-tarrant", "glass-barrow/deed", "glass-barrow/stewards-tomb", "glass-barrow/dawn-mirror", "glass-barrow/stillwater", "glass-barrow/hollin-end", "glass-barrow/old-wren", "hrobka-mapa"]} (Check how things are now)
      # Torra (character)
      Page: glass-barrow/torra
      Summary: Level 3 goliath barbarian with a maul. Former quarry worker who breaks things for a living and hates broken promises.
      Copied from: stories:glass-barrow/torra
      Now: Hraje Bára. U otevřených dveří mohyly, půjde dovnitř první. Slíbila Sunnivě, že tam nezůstane sama.
      
      Stood by when a quarry owner cheated thirty families, and has not stood by since. Knocks on every wall out of habit.
      
      - **Rage**, three times per long rest, one back on a short rest: a Bonus Action. Half damage from bludgeoning,
        piercing and slashing, +2 damage with Strength atta …

- #27 `read_page` {"pages": ["guide:tough", "guide:animated-armor", "guide:craft/writing-pages"]} (Creatures for the next fight)
      # Tough (monster)
      Page: guide:tough
      Summary: Medium or Small Humanoid, Neutral. CR 1/2, AC 12, HP 32. Attacks: Mace +4, Heavy Crossbow +3.
      
      ### Traits
      **Pack Tactics.** The tough has Advantage on an attack roll against a creature if at least one of the tough’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.
      
      ### Actions
      **Mace.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Bludgeoning damage.
      **Heavy Crossbow.** Ranged Attack Roll: +3, range 100/400 ft. Hit: 6 (1d10 + 1) Piercing damage.
      
      Stats: {"abilities":{"cha":{"mod":0,"save":0,"score …

- #28 `search` {"book": "campaign", "query": "Osbern event session kostra", "limit": 30}
      - event-3 | Event 3 (event): Lucan v boji přemluvil Osberna, ten přiznal, že místo krále neposlal svého syna a smlouvu schoval. Torra si plácla s kostrou, Ghazra otevřel rakev a Lucan přečetl smlouvu nahlas až do konce. Osbern došel klidu a hrdinové znají jméno Hareth.
      - event-2 | Event 2 (event): Maud půjčila klíč od hrobky, Ghazra před celou vsí slíbil, že ho vrátí. Torra slíbila králi, že se vrátí, a on nakreslil pohár, klíč a svíčku spojené s prázdnou židlí. Hrdinové odemkli Osbernovu hrobku.
      - event-1 | Event 1 (event): Lucan přečetl nápis na skle: Je konec, kdo usedne příští? Torra si s  …

- #29 `view_map` {"map": "glass-barrow/barrow-halls"}
      Story map, for reference only: nobody can be placed here.
          ABCDEFGHIJKLMNOPQRSTUVWXYZ
        1 ######################....
        2 #......#...=...#.....#....
        3 #.o..o.#.......#.ooo.#..oo
        4 #......+.......#.....#,,..
        5 #......#.T...T.#.....#,,.T
        6 #.o..o.#.......+.....#,,..
        7 #......#.......#.ooo.#..oo
        8 #......#.T...T.#.....#....
        9 ########.......#######....
       10 ...,,..###...###..........
       11 .......T.#...#.......T....
       12 .........##+##....,,......
       13 ..........................
      
      Labels:
      L2: stairs down to the seat
      H4: glass door
      H7: thin pane
      P6: glass door
      P3: thin pane
      V5: thin oute …

- #30 `edit_map` {"map": "sklenene-sine", "title": "Skleněné síně", "summary": "Síně v mohyle, jak je hrdinové vidí skrz sklo od otevřených předních dveří.", "use": "live", "changes": [{"op": "new", "width": 26, "height": 13}, {"op": "reveal", "source": "glass-barrow/barrow-halls", "from": "A1", "to": "Z13"}, {"op": "fill", "from": "L12", "to": "L12", "terrain": "/"}]} (Prepare the cutting, seen from the front door)
      Error: change 2 failed, so nothing was saved: that is the whole story map; reveal only the room or area that comes into view

- #31 `edit_map` {"map": "sklenene-sine", "title": "Skleněné síně", "summary": "Síně v mohyle, jak je hrdinové vidí skrz sklo od otevřených předních dveří.", "use": "live", "changes": [{"op": "new", "width": 26, "height": 13}, {"op": "reveal", "source": "glass-barrow/barrow-halls", "from": "A1", "to": "V9"}, {"op": "reveal", "source": "glass-barrow/barrow-halls", "from": "J10", "to": "N13"}, {"op": "reveal", "source": "glass-barrow/barrow-halls", "from": "W2", "to": "Y8"}, {"op": "fill", "from": "L12", "to": "L12", "terrain": "/"}]} (Prepare the cutting, seen from the front door)
      Saved sklenene-sine.
      Live map.
          ABCDEFGHIJKLMNOPQRSTUVWXYZ
        1 ######################
        2 #......#...=...#.....#...
        3 #.o..o.#.......#.ooo.#..o
        4 #......+.......#.....#,,.
        5 #......#.T...T.#.....#,,.
        6 #.o..o.#.......+.....#,,.
        7 #......#.......#.ooo.#..o
        8 #......#.T...T.#.....#...
        9 ########.......#######
       10          #...#
       11          #...#
       12          ##/##
       13          .....
      
      Terrain: # wall; . floor; + closed door; / open door; , difficult ground; T tree or pillar, blocks movement and sight; o furniture or low obstacle, difficult; = bridge or stairs; blank unexplored.  …

- #32 `edit_map` {"map": "sklenene-sine", "changes": [{"op": "label", "at": "L12", "text": "přední dveře, otevřené"}, {"op": "label", "at": "L2", "text": "schody dolů"}, {"op": "label", "at": "H4", "text": "skleněné dveře"}, {"op": "label", "at": "P6", "text": "skleněné dveře"}, {"op": "label", "at": "C3", "text": "lavice se štíty"}, {"op": "label", "at": "T3", "text": "kamenný stůl s mečem"}, {"op": "label", "at": "V5", "text": "tudy se dovnitř probíjejí cizí lidé"}, {"op": "place", "page": "glass-barrow/torra", "at": "L12"}, {"op": "place", "page": "glass-barrow/ghazra", "at": "K13"}, {"op": "place", "page": "glass-barrow/lucan", "at": "M13"}, {"op": "place", "page": "glass-barrow/king-hareth", "at": "L6"}, {"op": "place", "page": "glass-barrow/captain-dorrick", "at": "W5"}]} (Labels and starting positions)
      Saved sklenene-sine.
      Live map.
          ABCDEFGHIJKLMNOPQRSTUVWXYZ
        1 ######################
        2 #......#...=...#.....#...
        3 #.o..o.#.......#.ooo.#..o
        4 #......+.......#.....#,,.
        5 #......#.T...T.#.....#5,.
        6 #.o..o.#...4...+.....#,,.
        7 #......#.......#.ooo.#..o
        8 #......#.T...T.#.....#...
        9 ########.......#######
       10          #...#
       11          #...#
       12          ##1##
       13          .2.3.
      
      Objects:
      1 = glass-barrow/torra at L12
      2 = glass-barrow/ghazra at K13
      3 = glass-barrow/lucan at M13
      4 = glass-barrow/king-hareth at L6
      5 = glass-barrow/captain-dorrick at W5
      
      Labels:
      L12: přední dv …

- #33 `copy_page` {"from": "guide:tough", "count": 2, "title": "Žoldák", "map": "sklenene-sine", "at": ["X4", "X6"], "set": {"traits": [{"name": "Pack Tactics", "note": "Advantage on an attack if an ally who is not Incapacitated is within 5 feet of the target.", "when": "attack"}, {"name": "Ve dvojici", "note": "Bojují spolu. Odejdou, když je Dorrick Bloodied nebo když někdo zaplatí víc."}]}} (Dorrick's two toughs for three heroes)
      Copied guide:tough to zoldak-1, zoldak-2. traits: [{"name":"Pack Tactics","note":"The tough has Advantage on an attack roll against a creature if at least one of the tough’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition."}] -> [{"name":"Pack Tactics","note":"Advantage on an attack if an ally who is not Incapacitated is within 5 feet of the target.","when":"attack"},{"name":"Ve dvojici","note":"Bojují spolu. Odejdou, když je Dorrick Bloodied nebo když někdo zaplatí víc."}]. On sklenene-sine: X4, X6.
      zoldak-1 (6) at X4
      zoldak-2 (7) at X6

- #34 `copy_page` {"from": "guide:animated-armor", "count": 2, "title": "Skleněný strážce", "map": "sklenene-sine", "at": ["C4", "F4"], "set": {"traits": [{"name": "Two slams", "note": "Makes two Slam attacks each turn."}, {"name": "Chce prázdné síně", "note": "Staví se do dveří a vytlačuje lidi ven. Přestane při jménu krále nebo proti tomu, kdo odloží zbraň. Kdo bez dovolení nese Stillwater, je první cíl."}]}} (Glass guards for three heroes)
      Copied guide:animated-armor to skleneny-strazce-1, skleneny-strazce-2. traits: null -> [{"name":"Two slams","note":"Makes two Slam attacks each turn."},{"name":"Chce prázdné síně","note":"Staví se do dveří a vytlačuje lidi ven. Přestane při jménu krále nebo proti tomu, kdo odloží zbraň. Kdo bez dovolení nese Stillwater, je první cíl."}]. On sklenene-sine: C4, F4.
      skleneny-strazce-1 (8) at C4
      skleneny-strazce-2 (9) at F4

- #35 `write_page` {"type": "session", "title": "Sezení 1: Dveře se otevřely", "summary": "První sezení: hrdinové znají smlouvu i jméno krále a stojí u otevřených dveří mohyly, zatímco se z východu někdo probíjí dovnitř.", "text": "**Kde jsme.** První den, odpoledne, na skle jsou tři čárky. [[glass-barrow/torra]], [[glass-barrow/lucan]] a [[glass-barrow/ghazra]] stojí u otevřených předních dveří mohyly, s nimi [[glass-barrow/prior-sunniva]]. [[glass-barrow/king-hareth]] je v galerii a slyšel své jméno. Ghazra je lehce zraněný.\n\n**Co hrdinové chtějí**\n\n- Vyslechnout krále a dát mu odpověď na otázku, kdo usedne příští.\n- Nenechat Sunnivu v kopci samotnou, jak jí slíbili.\n- Torra chce králi předat nájem z Osbernovy rakve. Nese ho Ghazra.\n\n**Co je otevřené**\n\n- Kdo usedne a jak to udělat, aby tam nebyl sám. Střídání zatím nikdo nenavrhl a nikdo si nevšiml, že smlouva neříká, jak dlouho má další sedět. Hráčům to neprozrazuj jako známou věc.\n- [[glass-barrow/maud-tarrant]] chce lepší nápad než krále zazdít a odpověď ještě nedostala. O Sunnivině nabídce neví.\n- Kdo se probíjí dovnitř a proč. Hrdinové se s [[glass-barrow/captain-dorrick]] ani s [[glass-barrow/isaura-vane]] nesetkali a jejich jména neznají.\n\n**Co udělá druhá strana**\n\n- Dorrick se probíjí už teď, ne až druhou noc. Chce meč [[glass-barrow/stillwater]] a volnou cestu ven. O meči Isaura neví.\n- Isaura čeká ve stanu na východní straně. Chce, aby král vyšel jejím přičiněním a byl jí zavázaný.\n- Hluk přivolá skleněné strážce do tří kol.\n- Za soumraku král smaže jednu čárku.\n- Sunniva je spojenec a zrcadlo odvolala, takže boj o [[glass-barrow/dawn-mirror]] nejspíš nebude.\n\n**Příště.** Začni rovnou prasknutím skla na východě. Boj je připravený na mapě [[sklenene-sine]]: Dorrick, [[zoldak-1]] a [[zoldak-2]], v západní síni [[skleneny-strazce-1]] a [[skleneny-strazce-2]]. Čísla a taktika jsou v [[glass-barrow/fights]]. Iniciativa ještě nepadla.\n\n**Hráči**\n\n- Bára hraje Torru a ráda se s každým spřátelí: smajlík s králem, plácnutí s kostrou.\n- Honza hraje Lucana a vede rozhovory. Ke konci musel odejít, příště mu připomeň, jak to skončilo.\n- Kuba hraje Ghazru a příště chce výslovně boj.\n- Hrají pro pohodu a chtějí rychlé tempo. Rozpoznávání řeči komolí jména, tak je ber podle smyslu.\n- Vědí, že zůstávají na třetí úrovni a čtvrté dosáhnou na konci příběhu."} (Session 1 write-up)
      Created sezeni-1-dvere-se-otevrely.

- #36 `write_page` {"page": "glass-barrow/prior-sunniva", "summary": "Převorka Kanovníků jasného jitra. Přišla krále spálit, ale po přečtení smlouvy se spojila s hrdiny a chce usednout první."} (Old summary no longer true)
      Changed glass-barrow/prior-sunniva.

- #37 `write_page` {"page": "glass-barrow/isaura-vane", "now": "V hedvábném stanu východně od mohyly, její lidé se právě probíjejí dovnitř. Hrdinové ji nepotkali a neznají její jméno."} (State after session 1)
      Changed glass-barrow/isaura-vane.

- #38 `write_page` {"page": "glass-barrow/three-days", "now": "Je první den odpoledne, tři čárky. Dorrick se do síní probíjí už teď místo druhé noci a Sunniva odvolala zrcadlo, takže jeho příjezd i třetí úsvit nejspíš odpadnou."} (Clock after session 1)
      Changed glass-barrow/three-days.

- #39 `write_page` {"page": "glass-barrow/stillwater", "now": "Leží na kamenném stole ve východní síni mohyly. Dorrick se k němu právě probíjí."} (State after session 1)
      Changed glass-barrow/stillwater.

- #40 `update_stats` {"page": "campaign", "set": {"end_of_session.changed_pages.answer": "Sezení 1: stránky prošly kontrolou. Opraveno shrnutí Sunnivy, doplněn současný stav u Isaury, meče a časové osy. Osbern nemá vlastní stránku, je v hrobce a došel klidu.", "end_of_session.heroes.answer": "Sezení 1: zkontrolováno, beze změn. Ghazra je zraněný a nese nájem pro krále, Lucan má smlouvu a svitek.", "end_of_session.level.answer": "Sezení 1: zůstávají na úrovni 3, hráči vědí, že úroveň 4 přijde na konci příběhu.", "end_of_session.next_time.answer": "Sezení 1: ano, je to na stránce sezení. Příště začíná boj o síně, připravený na mapě sklenene-sine."}} (End of session 1 checks)
      Skleněná mohyla: end_of_session.changed_pages.answer: "" -> "Sezení 1: stránky prošly kontrolou. Opraveno shrnutí Sunnivy, doplněn současný stav u Isaury, meče a časové osy. Osbern nemá vlastní stránku, je v hrobce a došel klidu."; end_of_session.heroes.answer: "" -> "Sezení 1: zkontrolováno, beze změn. Ghazra je zraněný a nese nájem pro krále, Lucan má smlouvu a svitek."; end_of_session.level.answer: "" -> "Sezení 1: zůstávají na úrovni 3, hráči vědí, že úroveň 4 přijde na konci příběhu."; end_of_session.next_time.answer: "" -> "Sezení 1: ano, je to na stránce sezení. Příště začíná boj o síně …

- #41 `read_page` {"pages": ["sezeni-1-dvere-se-otevrely", "zoldak-1", "skleneny-strazce-2", "campaign"]}
      # Sezení 1: Dveře se otevřely (session)
      Page: sezeni-1-dvere-se-otevrely
      Summary: První sezení: hrdinové znají smlouvu i jméno krále a stojí u otevřených dveří mohyly, zatímco se z východu někdo probíjí dovnitř.
      
      **Kde jsme.** První den, odpoledne, na skle jsou tři čárky. [[glass-barrow/torra]], [[glass-barrow/lucan]] a [[glass-barrow/ghazra]] stojí u otevřených předních dveří mohyly, s nimi [[glass-barrow/prior-sunniva]]. [[glass-barrow/king-hareth]] je v galerii a slyšel své jméno. Ghazra je lehce zraněný.
      
      **Co hrdinové chtějí**
      
      - Vyslechnout krále a dát mu odpověď na otázku, kdo usedne př …

- #42 `view_map` {"map": "sklenene-sine"}
      Live map.
          ABCDEFGHIJKLMNOPQRSTUVWXYZ
        1 ######################
        2 #......#...=...#.....#...
        3 #.o..o.#.......#.ooo.#..o
        4 #.8..9.+.......#.....#,6.
        5 #......#.T...T.#.....#5,.
        6 #.o..o.#...4...+.....#,7.
        7 #......#.......#.ooo.#..o
        8 #......#.T...T.#.....#...
        9 ########.......#######
       10          #...#
       11          #...#
       12          ##1##
       13          .2.3.
      
      Objects:
      1 = glass-barrow/torra at L12
      2 = glass-barrow/ghazra at K13
      3 = glass-barrow/lucan at M13
      4 = glass-barrow/king-hareth at L6
      5 = glass-barrow/captain-dorrick at W5
      6 = zoldak-1 at X4
      7 = zoldak-2 at X6
      8 = sk …

- #43 `measure` {"map": "sklenene-sine", "from": "glass-barrow/torra", "to": "glass-barrow/captain-dorrick"}
      L12 to W5: 55 feet in a straight line.
      There is no known way to walk there.
      Line of sight: blocked at M12.

Reported: I've written up session 1, answered the end-of-session list and prepared the cutting; no fight was started. I read the session page, map, campaign page and one copy of each creature back to check them.

**New pages**
- Session page: `sezeni-1-dvere-se-otevrely`. All six events show on it.
- Live map: `sklenene-sine`
- Toughs: `zoldak-1`, `zoldak-2`
- Glass guards: `skleneny-strazce-1`, `skleneny-strazce-2`

I added short trait reminders to the four creature copies, such as Pack Tactics and when they give up.

**Positions**

| Who | Square |
|---|---|
| Torra | L12, in the open front door |
| G

### Debrief of session 1

1. **Carried in my head**
   - Who plays whom, and which garbled word meant what: "mód" was Maud, "raketa" was the coffin.
   - The time of day. I moved Sunniva's and Dorrick's arrivals by feel, and no tool keeps a clock.
   - Tomb geometry: who stood next to whom, and whether Ghazra leaving the lid provoked Osbern.
   - Promises, such as returning the key and giving the king his rent.

2. **Calls that belong together**
   - Starting the tomb fight took `edit_map`, two `copy_page` calls, another `edit_map`, `fight start` and `read_page`. One "prepare encounter" call could do most of it.
   - `fight end` and `save_event` also went together.

3. **Misleading or too much**
   - `start_campaign` returned the whole story, but only Torra of the four heroes, so I needed a second read before I could speak.
   - The specter's page says it can't speak, while the story has Osbern talking.
   - The smite reminder came after Ghazra's turn had already ended. I never offered Kuba the smite, though it would have finished that skeleton.
   - Every `save_event` needed long `now` texts, and I rewrote some that had hardly changed.

4. **Decided without checking or recording**
   - I set the Persuasion difficulties (18, 14, 15) myself.
   - I ignored the coffins' three-quarters cover for Ghazra's attack, because he stood in front of the opening.
   - Osbern skipped his opportunity attack and his turn. That suited his motive, but I didn't record it as a ruling.
   - Lucan read the deed without the DC 12 check, because he had already read the same script.
   - I gave Lucan the scroll without asking.
   - Ghazra and Lucan opened the door, although Bára wanted to call the name herself next time. I should have left that to her.

5. **What I'd change first**
   - Add an encounter setup call.
   - Pause before `next_turn` when a hit allows a player's choice, such as a smite.
   - Return short hero cards from `start_campaign`.
   - Add a campaign clock.

6. **Background agent**
   - I used one, after the goodbyes. It took about 84 seconds and 21 tool calls for the session page, the checklist and the next fight, and nobody waited.
   - It left Sunniva off the map, and whether the glass guards join is still open. It reported both.
   - It came too late to help with the tomb, which I prepared myself.
