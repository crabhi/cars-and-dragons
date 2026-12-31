# Tři začátečníci, česky, jedno sezení: full record

## Session 1

### Round 1.1

Bára: ahoj, chcem si zahrat draci doupe nebo dnd, jsme 3
Kuba: jo
Honza: ja to nikdy nehral

- `read_page` {"pages": ["guide:dungeon-mastering"]} (Read how to run the game before starting.)
      # Dungeon Mastering (craft)
      Page: guide:dungeon-mastering
      Summary: How to run this game, on one page. Read it before the first scene; it links to details for later.
      
      Your job is to give the players a story they will retell. You describe the world and play everyone in it except the
      players' characters. The players decide what their characters do, say and feel. The dice decide what is uncertain.
      
      ## The loop
      
      1. Describe the situation in two to five sentences: what they see, what is happening, what presses on them.
      2. Ask what they do. Stop there.
      3. Decide what their idea leads to. If it plainl …

- `search` {"book": "stories", "type": "story", "limit": 30} (See which adventures suit three players with a beginner.)
      - stories:vlci-zima/hrdinove-2-urovne | Hrdinové na 2. úrovni (story): Jak povýšit čtyři hotové hrdiny z 1. na 2. úroveň, s novými životy a schopnostmi. Raising the ready-made heroes to level 2.
      - stories:heroes | Ready-Made Heroes (story): Four level 1 characters for any story, one line each. Copy the chosen ones into the campaign.
      - stories:strasidlo-na-sovinci | Strašidlo na Sovinci (story): Lehký příběh pro začátečníky, 1. úroveň, jeden večer, 2 až 4 hráči. V hradní hospodě straší a hosté utíkají. Jedno strašidlo je falešné a druhé potřebuje pomoc. Easy, level 1, in Czech.
      - stories:glass- …

- `list_campaigns` {} (Check whether this group already has a game.)
      There are no campaigns yet. Use start_campaign to begin one.

- `read_page` {"pages": ["stories:strasidlo-na-sovinci/*", "stories:heroes", "guide:craft/playing-in-czech", "guide:craft/sessions"]} (Read the beginner story in Czech, the ready heroes, and advice for Czech play and starting.)
      # Strašidlo na Sovinci (story)
      Page: stories:strasidlo-na-sovinci
      Summary: Lehký příběh pro začátečníky, 1. úroveň, jeden večer, 2 až 4 hráči. V hradní hospodě straší a hosté utíkají. Jedno strašidlo je falešné a druhé potřebuje pomoc. Easy, level 1, in Czech.
      
      **Pro začátečníky.** Dvě až tři hodiny. Trocha strachu, trocha legrace a jeden boj ve sklepě, kterému se dá vyhnout jen
      chytře.
      
      ## Co se doopravdy děje
      
      Ve zřícenině Sovince má hospodu [[stories:strasidlo-na-sovinci/dorota]]. Poslední dva týdny tu v noci řinčí řetězy a po
      chodbě chodí bílá postava. Hosté odjíždějí a hospoda krachuje.
      
       …

**DM:**

> Ahoj! Budu vám dělat Pána jeskyně: popisuju svět, vy říkáte, co vaše postavy dělají, a když je něco nejisté, hodím kostkou. Honzo, pravidla znát nemusíš, stačí říct, co chceš udělat.
> 
> Pro dnešek navrhuju **Strašidlo na Sovinci**. V hospodě na hradní zřícenině v noci řinčí řetězy a hosté utíkají. Trocha strachu, trocha legrace, zhruba na 2-3 hodiny.
> 
> Vyberte si každý jednu postavu:
> 
> - **Bojovník:** vysloužilý voják s obrovským mečem, nesnáší nespravedlnost. Hraje se nejsnáz.
> - **Tulačka:** veselá zlodějka, která má pořád hlad. Plíží se, šplhá a otvírá zámky.
> - **Klerička:** tvrdohlavá léčitelka, která se hádá se svým bohem. Léčí, ale umí i praštit.
> - **Kouzelník:** zvědavý mladík, který si všechno zapisuje. Křehký, ale mocný.
> 
> Jméno, vzhled i to, jestli je to muž nebo žena, si můžete změnit.
> 
> Napište, koho chcete a jak se jmenuje. Kdybyste měli chuť na jiný typ příběhu, třeba záhadu nebo něco drsnějšího, řekněte. Jinak začneme hned, jak si vyberete.

*Honza privately (fun 2):* I got talked into this, so I'm picking whatever needs the least effort.

*Bára privately (fun 4):* A haunted inn sounds fun and a bit scary, and I'm happy to grab the hungry thief.

*Kuba privately (fun 3):* Big sword, easiest to play, done; I only skimmed the rest and want to get to hitting something.

### Round 1.2

Honza: asi bojovnik.. to je nejlehci ne
Bára: jaa chci tu tulacku!! bude se jmenovat Fanda, teda Františka.. a ma porad hlad jako ja :D
Kuba: bojovnik
ten velkej mec beru

- #1 `start_campaign` {"title": "Strašidlo na Sovinci", "summary": "Bára (tulačka Františka, řečená Fanda), Kuba a Honza (úplný začátečník) přijíždějí do hospody na hradě Sovinci, kde v noci straší.", "story": "stories:strasidlo-na-sovinci"} (The group accepted the story and is choosing characters.)
      Started. The campaign's ID is jolly-frog-banner. Pass it to every call from now on.
      The page "campaign" holds what matters for the whole campaign: {"end_of_session":{"changed_pages":{"answer":"","check":"Does the page of every person, place and item that changed say how things are now, in its summary too? Has everyone new got a page?"},"heroes":{"answer":"","check":"Do the characters' pages have the right hit points, spell slots, conditions, items and gold?"},"level":{"answer":"","check":"Pokud v hospodě přestalo strašit, ať už jakkoli, hrdinové postupují na 2. úroveň. Uprav jejich stránky a ř …

- `read_page` {"pages": ["stories:heroes/brannoc", "stories:heroes/tilly", "stories:heroes/ilse"]} (See the chosen heroes' stats and whether two fighters can differ.)
      # Brannoc (character)
      Page: stories:heroes/brannoc
      Summary: Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
      
      Left the army after an order he refused. Sends most of his money to the family of a friend who followed it.
      
      - **Second Wind**, twice per long rest: as a Bonus Action, regain 1d10 + 1 hit points.
      - **Great Weapon Fighting**: treat a 1 or 2 on the greatsword's damage dice as a 3.
      - **Graze**: when a greatsword attack misses, the target still takes 3 slashing damage.
      - **Savage Attacker**: once per turn, roll the weapon's damage dice twice and use eit …

- `view_map` {"map": "stories:strasidlo-na-sovinci/hospoda"} (Know the inn's layout before the first scene.)
          ABCDEFGHIJKLMNOPQRSTUV
        1 ######################
        2 #..........#...#...#.#
        3 #.oo...oo..#...#...#.#
        4 #..........##+###+##+#
        5 +..........+.........#
        6 #.oo...oo..#######+###
        7 #..........#....#...##
        8 #...oooo...+....+.=.##
        9 #..........#.oo.#...##
       10 ######################
      
      Labels:
      A5: vchod z nádvoří
      F8: pult
      N8: kuchyně
      S8: dveře do sklepa
      N2: pokoj pro hosty
      R2: pokoj pro hosty
      U2: poslední pokoj
      
      Terrain: # wall; . floor; + closed door; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

- #2 `copy_page` {"from": "stories:heroes/tilly", "title": "Františka"} (Bára chose the rogue and named her Františka, called Fanda.)
      Copied stories:heroes/tilly to frantiska.

**DM:**

> Fanda je ve hře! Františka je půlčice: velká asi jako dítě, zato mrštná, potichu se proplíží kamkoli a málokterý zámek jí odolá. V batohu má paklíče a doufá, že i něco k snědku.
> 
> Bojovníci klidně můžou být dva. **Kubo**, velký meč je tvůj.
> 
> **Honzo**, jo, bojovník je nejlehčí. Aby se vám postavy nepletly, vezmi si třeba **meč a štít**: dáváš menší rány, ale hůř se trefuje do tebe a můžeš chránit ostatní. Můžete být staří kamarádi z vojny. Kdyby tě víc lákalo léčení, je volná ještě klerička, ta je o kousek složitější.
> 
> Už jen dvě věci a jdeme na to:
> - **Honza:** bereš meč a štít, nebo radši kleričku?
> - **Honza a Kuba:** jak se vaše postavy jmenují?

*Honza privately (fun 2):* Fine, shield it is, just give me a name and let's start.

*Bára privately (fun 3):* The boys still have to pick names, so I'm just waiting and glad my halfling is in.

*Kuba privately (fun 3):* They want a name, so here's one; now can we please start and hit something.

### Round 1.3

Honza: jj stit. Venca
Kuba: borek

- #3 `copy_page` {"from": "stories:heroes/brannoc", "title": "Borek"} (Kuba plays the fighter with the greatsword, named Borek.)
      Copied stories:heroes/brannoc to borek.

- #4 `copy_page` {"from": "stories:heroes/brannoc", "title": "Venca", "set": {"ac": 18, "attacks": [{"name": "Longsword", "kind": "melee", "bonus": 5, "reach": 5, "damage": [{"dice": "1d8+3", "type": "slashing"}]}, {"name": "Javelin", "kind": "melee or ranged", "bonus": 5, "reach": 5, "range": [30, 120], "damage": [{"dice": "1d6+3", "type": "piercing"}]}]}} (Honza plays a fighter with sword and shield, named Venca.)
      Copied stories:heroes/brannoc to venca. ac: 16 -> 18; attacks: [{"bonus":5,"damage":[{"dice":"2d6+3","type":"slashing"}],"kind":"melee","name":"Greatsword","reach":5},{"bonus":5,"damage":[{"dice":"1d6+3","type":"piercing"}],"kind":"melee or ranged","name":"Javelin","range":[30,120],"reach":5}] -> [{"bonus":5,"damage":[{"dice":"1d8+3","type":"slashing"}],"kind":"melee","name":"Longsword","reach":5},{"bonus":5,"damage":[{"dice":"1d6+3","type":"piercing"}],"kind":"melee or ranged","name":"Javelin","range":[30,120],"reach":5}].

- #5 `search` {"book": "guide", "query": "Protection fighting style shield reaction"} (Check the shield style for Venca.)
      - guide:archery | Archery (feat): Fighting Style Feat (Prerequisite: Fighting Style Feature) You gain a +2 bonus to attack rolls you make with Ranged weapons.
      - guide:defense | Defense (feat): Fighting Style Feat (Prerequisite: Fighting Style Feature) While you’re wearing Light, Medium, or Heavy armor, you gain a +1 bonus to Armor Class.
      - guide:great-weapon-fighting | Great Weapon Fighting (feat): Fighting Style Feat (Prerequisite: Fighting Style Feature) When you roll damage for an attack you make with a Melee weapon that you are holding with two hands, you can treat any 1 or 2 on a damage d …

- #6 `search` {"book": "guide", "query": "longsword mastery sap"} (Check the longsword's mastery for Venca.)
      - guide:longsword | Longsword (weapon): Weapon, 1d8 Slashing. Versatile (1d10). Mastery: Sap.
      - guide:war-pick | War Pick (weapon): Weapon, 1d8 Piercing. Versatile (1d10). Mastery: Sap.
      - guide:spear | Spear (weapon): Weapon, 1d6 Piercing. Thrown (Range 20/60), Versatile (1d8). Mastery: Sap.
      - guide:morningstar | Morningstar (weapon): Weapon, 1d8 Piercing. —. Mastery: Sap.
      - guide:flail | Flail (weapon): Weapon, 1d8 Bludgeoning. —. Mastery: Sap.
      - guide:mace | Mace (weapon): Weapon, 1d6 Bludgeoning. —. Mastery: Sap.
      - guide:weapons-mastery-properties | Weapons: Mastery Properties (rule): Each  …

- #7 `write_page` {"page": "venca", "summary": "Hráč: Honza (úplný začátečník). Lidský bojovník 1. úrovně s mečem a štítem, vysloužilý voják.", "text": "Hraje **Honza**, nikdy nehrál: vysvětlovat jednoduše, schopnosti připomínat, až se hodí.\n\nVysloužilý voják, možná starý kamarád [[borek]] z vojny (návrh, hráči zatím nepotvrdili).\n\n- **Second Wind** (druhý dech), dvakrát za dlouhý odpočinek: bonusovou akcí si vrátí 1d10 + 1 životů.\n- **Protection** (styl boje se štítem): reakcí dá nevýhodu útoku na někoho do 5 stop od sebe.\n- **Sap**: když zasáhne dlouhým mečem, cíl má nevýhodu na svůj příští útok do začátku Vencova dalšího tahu.\n- **Savage Attacker**: jednou za tah hodí kostky zranění zbraně dvakrát a vybere si.\n- **Resourceful**: každý den začíná s hrdinskou inspirací, přehozením jedné kostky.\n- Nese: kroužkovou zbroj, štít, dlouhý meč, 6 oštěpů, dobrodružný batoh, 14 zlatých."} (Venca differs from the original: sword and shield, and Honza is a beginner.)
      Changed venca.

- #8 `write_page` {"page": "borek", "summary": "Hráč: Kuba. Lidský bojovník 1. úrovně s obrovským obouručním mečem, vysloužilý voják, nesnáší nespravedlnost."} (Record who plays Borek.)
      Changed borek.

- #9 `write_page` {"page": "frantiska", "summary": "Hráčka: Bára. Františka, řečená Fanda, půlčice a tulačka 1. úrovně. Veselá zlodějka, která má pořád hlad."} (Record who plays Fanda.)
      Changed frantiska.

- #10 `edit_map` {"map": "hospoda-ted", "title": "Hospoda teď", "summary": "Živá mapa hospody: co hráči už viděli a kde kdo je.", "changes": [{"op": "new", "width": 22, "height": 10}, {"op": "reveal", "source": "strasidlo-na-sovinci/hospoda", "from": "A1", "to": "L10"}, {"op": "place", "page": "borek", "at": "B5"}, {"op": "place", "page": "venca", "at": "B6"}, {"op": "place", "page": "frantiska", "at": "C5"}, {"op": "place", "page": "strasidlo-na-sovinci/dorota", "at": "F9"}]} (The heroes enter the taproom in the first scene.)
      Saved hospoda-ted.
          ABCDEFGHIJKLMNOPQRSTUV
        1 ############
        2 #..........#
        3 #.oo...oo..#
        4 #..........#
        5 +13........+
        6 #2oo...oo..#
        7 #..........#
        8 #...oooo...+
        9 #....4.....#
       10 ############
      
      Objects:
      1 = borek at B5
      2 = venca at B6
      3 = frantiska at C5
      4 = strasidlo-na-sovinci/dorota at F9
      
      Terrain: # wall; . floor; + closed door; o furniture or low obstacle, difficult; blank unexplored. One square is 5 feet.

**DM:**

> Máme partu!
> 
> - **Borek:** ramenatý chlap s mečem dlouhým skoro jako on sám. Z armády odešel, když odmítl nespravedlivý rozkaz.
> - **Venca:** taky vysloužilý voják, v kroužkové zbroji a se štítem. Je silný a hodně vydrží.
> - **Fanda:** sahá jim oběma sotva k pasu a kručí jí v břiše.
> 
> ---
> 
> Bouřka vás zastihla na cestě pod hradem Sovincem. Promočení na kost doběhnete přes nádvoří k hospodě, a vtom se dveře rozletí. Ven se vyřítí tlustý kupec s kufrem v každé ruce, za ním jeho žena v noční čepici.
> 
> „Už ani hodinu! Řetězy! A to *bílé*!“ zaječí kupec a div neporazí Vencu.
> 
> Uvnitř hučí krb, od stropu visí cibule a voní guláš. Všechny stoly jsou prázdné, jen na jednom se ještě kouří z nedojedených talířů. Za pultem stojí rázná hospodská s naběračkou v ruce a kouká na vás, jako by přišlo vysvobození.
> 
> „Pojďte dál, honem, sedněte si! Guláš je teplý. A vy dva...“ změří si meč a štít, „vy nevypadáte, že byste se báli tmy. Že ne?“
> 
> Kupec s kufry zatím klopýtá deštěm přes nádvoří k bráně.
> 
> **Co uděláte?** Můžete mluvit s hospodskou, zastavit kupce, porozhlédnout se nebo cokoli jiného. Honzo, prostě napiš, co Venca udělá nebo řekne.

*Honza privately (fun 3):* Food in a haunted pub is something I can get behind, the rest can wait.

*Bára privately (fun 4):* Free abandoned goulash is exactly what my always-hungry thief would go for, and the ghost setup has me curious.

*Kuba privately (fun 3):* Skimmed the intro, caught something about a ghost and chains, and I want to go hit it right away.

### Round 1.4

Honza: ja si dam ten gulas
Bára: jdu dojist ten gulas co tam zbyl na stole :D
Kuba: kde je to strasidlo
prastim ho

**DM:**

> Hospodská se představí jako Dorota a než se Venca stačí posadit, má před sebou plnou mísu guláše a půl bochníku chleba. Je výborný.
> 
> Fanda se vyšplhá na židli k opuštěnému stolu. Kupec tam nechal skoro celou porci a ještě knedlík navíc. Vzápětí jí na koleni přistane těžká chlupatá hlava: zpod pultu přišel velký pes a kouká na ten knedlík úplně stejně jako ona.
> 
> „To je Baryk. Tomu nic nedávej, ten už večeřel. Dvakrát,“ houkne Dorota a otočí se k Borkovi.
> 
> „Praštit? No konečně někdo! Jenže ono chodí až o půlnoci. Už dva týdny. Nejdřív řinčí řetězy, pak zhasnou svíčky a tamhle po chodbě,“ ukáže naběračkou na dveře vpravo, „jde bílá postava. Hosté mi utíkají, ještě týden a můžu zavřít. Vyžeňte ho a máte **dvacet zlatých**, nocleh a guláš do konce života.“
> 
> Venku zahřmí. Do půlnoci zbývají asi dvě hodiny.
> 
> **Co uděláte?** Můžete se Doroty vyptávat, prohlédnout chodbu a pokoje nebo na strašidlo nachystat past.
> 
> A Fando, dostane Baryk ten knedlík?

*Honza privately (fun 3):* Stew for life is a solid offer, and I'm slowly starting to care as long as beer comes with it.

*Bára privately (fun 5):* The dog begging for my dumpling is the best part so far, and I'm having a great time.

*Kuba privately (fun 3):* Waiting two hours for a ghost sounds boring, so I'm going through that door now and hoping something is there to hit.

### Round 1.5

Honza: a pivo je v tom taky?
Bára: jj dam mu pulku.. ale tajne pod stolem :D muzu ho pohladit?
Kuba: jdu do ty chodby
s mecem

- #11 `edit_map` {"map": "hospoda-ted", "changes": [{"op": "reveal", "source": "strasidlo-na-sovinci/hospoda", "from": "L4", "to": "V6"}, {"op": "place", "page": "borek", "at": "R5"}, {"op": "place", "page": "venca", "at": "E6"}, {"op": "place", "page": "frantiska", "at": "G3"}]} (Borek walks into the corridor while the others sit at tables.)
      Saved hospoda-ted.
          ABCDEFGHIJKLMNOPQRSTUV
        1 ############
        2 #..........#
        3 #.oo..3oo..#
        4 #..........##+###+##+#
        5 +..........+.....1...#
        6 #.oo2..oo..#######+###
        7 #..........#
        8 #...oooo...+
        9 #....4.....#
       10 ############
      
      Objects:
      1 = borek at R5
      2 = venca at E6
      3 = frantiska at G3
      4 = strasidlo-na-sovinci/dorota at F9
      
      Terrain: # wall; . floor; + closed door; o furniture or low obstacle, difficult; blank unexplored. One square is 5 feet.

- #12 `roll_action` {"actions": [{"kind": "check", "actor": "borek", "skill": "perception", "dc": 12, "reason": "Borek looks over the corridor. Everyone sees the wax drops; success also shows a muddy boot print at the cellar door, failure means he only sees the wax."}]}
      Borek: perception, 15+3 = 18 against DC 12: success.

- #13 `write_page` {"page": "strasidlo-na-sovinci/dorota", "append": "\n\n**Ve hře:** Slíbila hrdinům 20 zlatých, nocleh a doživotní guláš za vyhnání strašidla. Řekla jim: straší dva týdny, vždy o půlnoci řetězy, zhasnou svíčky, bílá postava na chodbě. O klíči od sklepa a prostěradle zatím nemluvila. Hrdinové přišli asi ve 22 hodin. Fanda se skamarádila se psem Barykem (půlka knedlíku)."} (Record the deal and what the players know so far.)
      Changed strasidlo-na-sovinci/dorota.

**DM:**

> „Pivo? Chlapče, pivo je v tom *hlavně*,“ zasměje se Dorota a postaví před Vencu korbel s pěnou až přes okraj.
> 
> Půlka knedlíku pod stolem zmizí i s kusem Fandina rukávu. Baryk se nechá drbat za uchem, spokojeně funí a převalí se jí na nohy. Fanda má nového nejlepšího přítele, jen teď nemůže vstát.
> 
> Borek zatím s taseným mečem vejde do chodby. Je tu zima a tma, svítí jen jedna svíčka na zdi. Vlevo jsou tři dveře do pokojů pro hosty, vpravo vzadu jedny těžší, okované. Je ticho.
> 
> Pak si něčeho všimne. Po podlaze vedou kapky vosku až k těm okovaným dveřím. A přímo před nimi je v zaschlém blátě krásně obtisknutá **podrážka boty**. Velké, chlapské.
> 
> Že by strašidlo nosilo boty?
> 
> **Borku, co s tím uděláš?** Můžeš zkusit ty dveře, nakouknout do pokojů nebo zavolat ostatní.
> 
> **Venco a Fando,** vy sedíte v teple s hospodskou, která si očividně ráda povídá. Chcete z ní něco vytáhnout, nebo jdete za Borkem?

*Honza privately (fun 3):* A boot print means someone's faking the ghost, and I actually want to know who, as long as I can ask without putting down my beer.

*Bára privately (fun 4):* The boot print suggests a fake ghost, and I want to know who holds the key while I stay safely with the dog.

*Kuba privately (fun 4):* A locked-looking iron door and a boot print, finally something I can kick.

### Round 1.6

Honza: hele co je za tema dverma vzadu
Bára: pani Doroto co je za temi tezkymi dvermi? a ma nekdo od nich klic
Kuba: vykopnu ty dvere

- #14 `roll_action` {"actions": [{"kind": "check", "actor": "borek", "skill": "athletics", "dc": 13, "reason": "Borek kicks the locked cellar door. Success: it bursts open. Failure: it holds. Either way the whole cellar hears it."}]}
      Borek: athletics, 10+5 = 15 against DC 13: success.

- #15 `view_map` {"map": "strasidlo-na-sovinci/sklep"} (Know what lies behind the cellar door.)
          ABCDEFGHIJKLMNOPQR
        1 ########+#########
        2 #=......,.....oo.#
        3 #..oo.........oo.#
        4 #..oo....oo......#
        5 #........oo......#
        6 #..oo............+
        7 #..oo.....,...oo.#
        8 #.............oo.#
        9 ##################
      
      Labels:
      B2: schody nahoru
      D3: sudy s vínem
      J4: stůl, lucerna a kostky
      O2: bedny s kradeným zbožím
      R6: tajná chodba k potoku
      I1: zamčené dveře, za kterými něco klepe
      
      Terrain: # wall; . floor; + closed door; , difficult ground; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

- #16 `read_page` {"pages": ["guide:bandit", "guide:craft/running-fights"]} (A fight in the cellar may be close.)
      # Bandit (monster)
      Page: guide:bandit
      Summary: Medium or Small Humanoid, Neutral. CR 1/8, AC 12, HP 11. Attacks: Scimitar +3, Light Crossbow +3.
      
      ### Actions
      **Scimitar.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Slashing damage.
      **Light Crossbow.** Ranged Attack Roll: +3, range 80/320 ft. Hit: 5 (1d8 + 1) Piercing damage.
      
      Stats: {"abilities":{"cha":{"mod":0,"save":0,"score":10},"con":{"mod":1,"save":1,"score":12},"dex":{"mod":1,"save":1,"score":12},"int":{"mod":0,"save":0,"score":10},"str":{"mod":0,"save":0,"score":11},"wis":{"mod":0,"save":0,"score":10}},"ac":12,"attacks":[{"bonu …

- #17 `edit_map` {"map": "hospoda-ted", "changes": [{"op": "reveal", "source": "strasidlo-na-sovinci/hospoda", "from": "R7", "to": "T9"}, {"op": "fill", "from": "S6", "to": "S6", "terrain": "/"}, {"op": "place", "page": "borek", "at": "S5"}]} (Borek has kicked the cellar door open and sees the stairs.)
      Saved hospoda-ted.
          ABCDEFGHIJKLMNOPQRSTUV
        1 ############
        2 #..........#
        3 #.oo..3oo..#
        4 #..........##+###+##+#
        5 +..........+......1..#
        6 #.oo2..oo..#######/###
        7 #..........#     ...
        8 #...oooo...+     .=.
        9 #....4.....#     ...
       10 ############
      
      Objects:
      1 = borek at S5
      2 = venca at E6
      3 = frantiska at G3
      4 = strasidlo-na-sovinci/dorota at F9
      
      Terrain: # wall; . floor; + closed door; / open door; o furniture or low obstacle, difficult; = bridge or stairs; blank unexplored. One square is 5 feet.

- #18 `write_page` {"page": "campaign", "append": "\n\n**Průběh:** Hráči: Bára (frantiska), Kuba (borek), Honza (venca, úplný začátečník). Kolem 22. hodiny, dvě hodiny před půlnocí, našel Borek v chodbě kapky vosku a otisk boty u dveří do sklepa a dveře vykopl. Parta ve sklepě ránu slyšela a ztichla, nejde ji už překvapit. Dorota řekla, že klíč od sklepa zmizel před dvěma týdny. Živá mapa hospody: hospoda-ted."} (The kicked door changes what the gang in the cellar knows.)
      Changed campaign.

**DM:**

> „Tam? To je jen sklep, víno a staré krámy,“ mávne rukou Dorota. „Klíč byl jediný a někam se mi zatoulal. Počkej, kdy to bylo... no, před dvěma týdny. Zrovna když to tu začalo...“ Zarazí se s naběračkou ve vzduchu. „Hm.“
> 
> **PRÁSK!**
> 
> Celá hospoda se otřese a z trámu spadne cibule. Baryk vyskočí a rozštěká se.
> 
> „...To byly moje dveře, že?“ řekne Dorota.
> 
> Byly. Borek je vyrazil na první kopnutí, visí na jednom pantu. Za nimi vedou dolů kamenné schody, na nich další kapky vosku. Zdola táhne zima, vůně vína a slabé žluté světlo.
> 
> A Borek ještě zachytí zvuk kostek, které se kutálejí po stole. Pak někdo sykne: „*Pšššt!*“ a je úplné ticho.
> 
> Dole někdo je. A teď už ví, že jste tady.
> 
> **Co uděláte?** Borek stojí nahoře na schodech, Venca s Fandou jsou u něj za pár vteřin, jestli chtějí. Můžete dolů vtrhnout, zavolat na ně, nebo vymyslet nějakou lest. Fanda se umí plížit skoro neslyšně a Venca se štítem je dobrý na to, aby šel první.

*Honza privately (fun 4):* Someone's down there playing dice and pretending to be a ghost, and now I really want to see their faces.

*Bára privately (fun 5):* The dice and the shushing suggest people faking a ghost, and it's exciting and just spooky enough.

*Kuba privately (fun 5):* Door flew off, someone's hiding downstairs, this is exactly what I came for.

### Round 1.7

Honza: dopiju a jdu prvni. mam stit
Bára: ja se bojim ale jdu.. plizim se za Vencou, at jde prvni on s tim stitem :D
Kuba: bezim dolu!!
kdo tam je dostane

- #19 `copy_page` {"from": "guide:bandit", "title": "Lapka", "count": 2} (Vendelín has one henchman for each hero beyond the first.)
      Copied guide:bandit to lapka-1, lapka-2.

- #20 `write_page` {"page": "strasidlo-na-sovinci/vendelin", "stats": {"ac": 12, "hp": 11, "max_hp": 11, "speed": "30 ft.", "initiative": 1, "proficiency": 2, "conditions": [], "abilities": {"str": {"mod": 0, "save": 0, "score": 11}, "dex": {"mod": 1, "save": 1, "score": 12}, "con": {"mod": 1, "save": 1, "score": 12}, "int": {"mod": 0, "save": 0, "score": 10}, "wis": {"mod": 0, "save": 0, "score": 10}, "cha": {"mod": 0, "save": 0, "score": 10}}, "attacks": [{"name": "Scimitar", "kind": "melee", "bonus": 3, "reach": 5, "damage": [{"dice": "1d6+1", "type": "slashing"}]}, {"name": "Light Crossbow", "kind": "ranged", "bonus": 3, "range": [80, 320], "damage": [{"dice": "1d8+1", "type": "piercing"}]}]}} (Vendelín needs bandit stats for the fight.)
      Changed strasidlo-na-sovinci/vendelin.

- #21 `write_page` {"title": "Matěj", "type": "npc", "summary": "Vendelínův synovec, který v prostěradle dělá strašidlo. Bojí se tmy a nebojuje.", "text": "Vyděšený kluk, synovec [[strasidlo-na-sovinci/vendelin]]. Pes Baryk ho zná a má ho rád. Radši by zůstal u [[strasidlo-na-sovinci/dorota]] v kuchyni. V boji se schovává mezi bednami.", "stats": {"ac": 10, "hp": 4, "max_hp": 4, "conditions": []}} (Matěj is in the cellar and has no page yet.)
      Created matej.

- #22 `roll_action` {"actions": [{"kind": "check", "actor": "frantiska", "skill": "stealth", "dc": 12, "reason": "Fanda sneaks down behind Venca while the gang watches the two fighters. Success: nobody notices her and she starts hidden. Failure: they see her too."}]}
      Františka: stealth, 8+7 = 15 against DC 12: success.

- #23 `edit_map` {"map": "sklep-ted", "title": "Sklep teď", "summary": "Živá mapa sklepa: kde kdo stojí. Dveře R6 jsou tajné, hráči o nich zatím nevědí.", "changes": [{"op": "new", "width": 18, "height": 9}, {"op": "reveal", "source": "strasidlo-na-sovinci/sklep"}, {"op": "place", "page": "borek", "at": "D2"}, {"op": "place", "page": "venca", "at": "C2"}, {"op": "place", "page": "frantiska", "at": "C3"}, {"op": "place", "page": "lapka-1", "at": "I3"}, {"op": "place", "page": "lapka-2", "at": "I6"}, {"op": "place", "page": "strasidlo-na-sovinci/vendelin", "at": "L4"}, {"op": "place", "page": "matej", "at": "N3"}]} (The heroes reach the bottom of the cellar stairs and face the gang.)
      Saved sklep-ted.
          ABCDEFGHIJKLMNOPQR
        1 ########+#########
        2 #=21....,.....oo.#
        3 #.3oo...4....7oo.#
        4 #..oo....oo6.....#
        5 #........oo......#
        6 #..oo...5........+
        7 #..oo.....,...oo.#
        8 #.............oo.#
        9 ##################
      
      Objects:
      1 = borek at D2
      2 = venca at C2
      3 = frantiska at C3
      4 = lapka-1 at I3
      5 = lapka-2 at I6
      6 = strasidlo-na-sovinci/vendelin at L4
      7 = matej at N3
      
      Terrain: # wall; . floor; + closed door; , difficult ground; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

- #24 `fight` {"action": "start", "who": ["borek", "venca", "frantiska", "lapka-1", "lapka-2", "strasidlo-na-sovinci/vendelin"], "advantage": ["frantiska"]} (Borek charges the gang, and Fanda is hidden.)
      Borek: 20+1 = 21
      Venca: 9+1 = 10
      Františka: 16+3 = 19 with advantage, dropping 5
      Lapka 1, Lapka 2: 18+1 = 19
      Vendelín Kos: 7+1 = 8
      
      Round 1.
      > 21 Borek (borek): HP 12/12, AC 16
      - 19 Františka (frantiska): HP 10/10, AC 14
      - 19 Lapka 1 (lapka-1): HP 11/11, AC 12; Lapka 2 (lapka-2): HP 11/11, AC 12
      - 10 Venca (venca): HP 12/12, AC 18
      - 8 Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 11/11, AC 12
      It is the turn of Borek. Resolve this turn only, then call next.

**DM:**

> Borek seběhne schody po dvou. Venca do sebe obrátí zbytek piva a dupe se štítem hned za ním. Fanda se proplíží za jeho zády a skrčí se za sud tak tiše, že o ní **dole nikdo neví**.
> 
> Sklep je dlouhý a nízký. Uprostřed stojí stůl s lucernou, kostkami a hromádkou mincí, vzadu bedny. Asi deset kroků před vámi jsou **dva lapkové** se šavlemi, každý z jedné strany stolu. Za stolem stojí chlapík v kostkované vestě a blýská se mu zlatý zub. A mezi bednami se krčí vyděšený kluk **s bílým prostěradlem v náručí**.
> 
> „No ne, hosti!“ zazubí se Zlatý zub, ale couvá. „Hoši, ukažte pánům, kudy ven!“
> 
> Lapkové zvednou šavle. **Začíná boj!** Teď se budete střídat po jednom: v každém kole můžete popoběhnout a udělat jednu věc, třeba zaútočit. Pořadí určily kostky: Borek, Fanda, oba lapkové, Venca a nakonec Zlatý zub.
> 
> **Borku, jsi na řadě a byl jsi nejrychlejší ze všech.** Na kteréhokoli lapku doběhneš a ještě se stihneš ohnat mečem. Co uděláš?

*Honza privately (fun 4):* A fight with a gold-toothed crook and a kid holding a bedsheet is great, but it's Borek's turn so I'm just crunching crisps and waiting.

*Bára privately (fun 4):* The fake ghost is revealed and the fight is on, but it's Borek's turn, so I'm staying hidden behind my barrel.

*Kuba privately (fun 5):* Finally a fight and I go first, best moment so far.

### Round 1.8

Kuba: seknu toho blizsiho
vsi silou

- #25 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "borek", "at": "H3"}]} (Borek runs up to the nearer henchman.)
      Saved sklep-ted.
      borek (1): D2 -> H3

- #26 `roll_action` {"actions": [{"kind": "attack", "actor": "borek", "target": "lapka-1", "attack": "Greatsword", "apply_damage": false, "reason": "Borek swings at the nearer henchman. On a hit he rolls damage twice (Savage Attacker, 1s and 2s count as 3); on a miss Graze still deals 3."}]}
      Borek against Lapka 1: Greatsword, 20+5 = 25 against AC 12: CRITICAL HIT. Damage: 15 (15 slashing from 4d6+3: 2, 2, 2, 6). Not applied to lapka-1.

- #27 `update_stats` {"page": "lapka-1", "set": {"hp": 0}, "add": {"conditions": "unconscious"}} (Borek's critical hit drops him; Kuba will say whether he is dead or only knocked out.)
      Lapka 1: hp: 11 -> 0; conditions: ["unconscious"]

- #28 `fight` {"action": "next"} (Borek's turn is over.)
      Round 1.
      - 21 Borek (borek): HP 12/12, AC 16
      > 19 Františka (frantiska): HP 10/10, AC 14
      - 19 Lapka 1 (lapka-1): HP 0/11, AC 12, unconscious; Lapka 2 (lapka-2): HP 11/11, AC 12
      - 10 Venca (venca): HP 12/12, AC 18
      - 8 Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 11/11, AC 12
      It is the turn of Františka. Resolve this turn only, then call next.

**DM:**

> **Dvacítka! Nejlepší možný hod, kritický zásah!**
> 
> Borek přeběhne sklep a obrovský meč zasviští. Lapka se stihne jen podivit. Rána ho smete přes stůl, kostky a mince se rozletí po celém sklepě a šavle zacinká o zeď. Je po boji, aspoň pro něj.
> 
> **Kubo, ty rozhodneš:** je mrtvý, nebo jsi ho vzal naplocho a je jen v bezvědomí?
> 
> Druhý lapka zbledne a polkne. Zlatému zubu na chvilku zmizí úsměv. „To... to byl můj nejlepší člověk!“
> 
> **Fando, teď ty!** Krčíš se za sudem a pořád o tobě nikdo neví. Máš luk i krátký meč, a když někoho překvapíš ze zálohy, trefíš se snáz a zraníš ho víc. Druhý lapka kouká jen na Borka, Zlatý zub stojí za stolem. Nebo tě napadá něco jiného? Kolem je spousta sudů s vínem, na stole stojí lucerna a ten kluk s prostěradlem se klepe strachy.

*Honza privately (fun 4):* That crit was genuinely awesome and I want my turn to come around now.

*Bára privately (fun 5):* A critical hit and now my ambush turn, which is really fun; I'd rather wound him than kill him.

*Kuba privately (fun 5):* A natural 20 on my first swing, I'm loving this.

### Round 1.9

Honza: ty voe 20 😂
Bára: strelim z luku po tom druhym lapkovi!! do nohy
Kuba: DVACITKA!!! 💪
nn jen spi, at nam pak rekne veci

- #29 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "frantiska", "at": "C5"}]} (Fanda creeps along the barrels to a clear line of fire.)
      Saved sklep-ted.
      frantiska (3): C3 -> C5

- #30 `write_page` {"page": "lapka-1", "summary": "Lapka z Vendelínovy party. Borek ho srazil naplocho, žije a je v bezvědomí; hrdinové ho chtějí vyslechnout."} (Kuba chose to knock him out and question him later.)
      Changed lapka-1.

- #31 `roll_action` {"actions": [{"kind": "attack", "actor": "frantiska", "target": "lapka-2", "attack": "Shortbow", "advantage": "advantage", "reason": "Fanda shoots from hiding at the second henchman's leg, with Advantage and Sneak Attack. A hit wounds him, a miss gives her away."}]}
      Františka against Lapka 2: Shortbow, 15+5 (advantage, dropped 11) = 20 against AC 12: hit. Damage: 9 (6 piercing from 1d6+3: 3; 3 piercing from 1d6: 3). lapka-2 hp: 11 -> 2, saved. [advantage: the DM's call]

- #32 `fight` {"action": "next"} (Fanda's turn is over.)
      Round 1.
      - 21 Borek (borek): HP 12/12, AC 16
      - 19 Františka (frantiska): HP 10/10, AC 14
      > 19 Lapka 1 (lapka-1): HP 0/11, AC 12, unconscious; Lapka 2 (lapka-2): HP 2/11, AC 12
      - 10 Venca (venca): HP 12/12, AC 18
      - 8 Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 11/11, AC 12
      It is the turn of Lapka 1, Lapka 2. Resolve this turn only, then call next.

- #33 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "lapka-2", "at": "H4"}]} (The wounded henchman limps at Borek.)
      Saved sklep-ted.
      lapka-2 (5): I6 -> H4

- #34 `roll_action` {"actions": [{"kind": "attack", "actor": "lapka-2", "target": "borek", "attack": "Scimitar", "reason": "The limping henchman slashes at Borek. A hit wounds Borek, a miss leaves him exposed."}]}
      Lapka 2 against Borek: Scimitar, 17+3 = 20 against AC 16: hit. Damage: 6 (6 slashing from 1d6+1: 5). borek hp: 12 -> 6, saved.

- #35 `fight` {"action": "next"} (The henchmen's turn is over after the attack.)
      Round 1.
      - 21 Borek (borek): HP 6/12, AC 16
      - 19 Františka (frantiska): HP 10/10, AC 14
      - 19 Lapka 1 (lapka-1): HP 0/11, AC 12, unconscious; Lapka 2 (lapka-2): HP 2/11, AC 12
      > 10 Venca (venca): HP 12/12, AC 18
      - 8 Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 11/11, AC 12
      It is the turn of Venca. Resolve this turn only, then call next.

**DM:**

> Fanda se přikrčená posune podél sudů, natáhne luk a... **fííí!** Šíp se lapkovi zabodne přímo do stehna. Zařve a málem upadne. Vůbec netuší, odkud to přišlo.
> 
> Bolest ho ale rozzuří. Dokulhá k Borkovi a sekne ho šavlí přes rameno. **Borek ztrácí 6 životů, zbývá mu 6 z 12.** Je to šrám, který pálí, ale stojí pevně. Ještě jedna taková a bude zle.
> 
> Zlatý zub za stolem pokukuje po zadní zdi, jako by tam něco hledal.
> 
> **Venco, teď ty!** Lapka stojí hned u Borka, kulhá a sotva se drží na nohou. Doběhneš k němu a ještě stihneš seknout mečem. Když budeš stát vedle Borka, můžeš ho navíc krýt štítem: až na něj někdo zaútočí, bude se mu trefovat hůř. Nebo se můžeš vrhnout na Zlatého zuba, případně zkusit něco úplně jiného.
> 
> Co Venca udělá?

*Honza privately (fun 4):* Finally my turn, and protecting my mate while finishing off the limping guy feels properly good.

*Bára privately (fun 4):* The fight is tense now that Borek is hurt, and I'm enjoying that my arrow actually mattered.

*Kuba privately (fun 4):* Got cut and I'm half dead, but it's still fun; I want that limping guy down.

### Round 1.10

Honza: jdu k borkovi, seknu ho a kryju kubu stitem
Bára: venco kryj borka!!
Kuba: au
venco sejmi ho

- #36 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "venca", "at": "G4"}]} (Venca runs to Borek's side, next to the wounded henchman.)
      Saved sklep-ted.
      venca (2): C2 -> G4

- #37 `roll_action` {"actions": [{"kind": "attack", "actor": "venca", "target": "lapka-2", "attack": "Longsword", "reason": "Venca strikes the wounded henchman. A hit drops him, a miss leaves him standing by Borek."}]}
      Venca against Lapka 2: Longsword, 13+5 = 18 against AC 12: hit. Damage: 4 (4 slashing from 1d8+3: 1). lapka-2 hp: 2 -> 0, saved.

- #38 `update_stats` {"page": "lapka-2", "add": {"conditions": "unconscious"}} (Venca dropped him; Honza will say whether he lives.)
      Lapka 2: conditions: ["unconscious"]

- #39 `fight` {"action": "next"} (Venca's turn is over; now Vendelín.)
      Round 1.
      - 21 Borek (borek): HP 6/12, AC 16
      - 19 Františka (frantiska): HP 10/10, AC 14
      - 19 Lapka 1 (lapka-1): HP 0/11, AC 12, unconscious; Lapka 2 (lapka-2): HP 0/11, AC 12, unconscious
      - 10 Venca (venca): HP 12/12, AC 18
      > 8 Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 11/11, AC 12
      It is the turn of Vendelín Kos. Resolve this turn only, then call next.

- #40 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "strasidlo-na-sovinci/vendelin", "at": "Q6"}, {"op": "fill", "from": "R6", "to": "R6", "terrain": "/"}]} (Vendelín runs to the secret door and spends his action opening it, but waits for Matěj.)
      Saved sklep-ted.
          ABCDEFGHIJKLMNOPQR
        1 ########+#########
        2 #=......,.....oo.#
        3 #..oo..14....7oo.#
        4 #..oo.25.oo......#
        5 #.3......oo......#
        6 #..oo...........6/
        7 #..oo.....,...oo.#
        8 #.............oo.#
        9 ##################
      
      Objects:
      1 = borek at H3
      2 = venca at G4
      3 = frantiska at C5
      4 = lapka-1 at I3
      5 = lapka-2 at H4
      6 = strasidlo-na-sovinci/vendelin at Q6
      7 = matej at N3
      
      Terrain: # wall; . floor; + closed door; / open door; , difficult ground; o furniture or low obstacle, difficult; = bridge or stairs. One square is 5 feet.

- #41 `fight` {"action": "next"} (Vendelín has moved and opened the door; round 2 starts with Borek.)
      Round 2.
      > 21 Borek (borek): HP 6/12, AC 16
      - 19 Františka (frantiska): HP 10/10, AC 14
      - 19 Lapka 1 (lapka-1): HP 0/11, AC 12, unconscious; Lapka 2 (lapka-2): HP 0/11, AC 12, unconscious
      - 10 Venca (venca): HP 12/12, AC 18
      - 8 Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 11/11, AC 12
      It is the turn of Borek. Resolve this turn only, then call next.

- #42 `measure` {"map": "sklep-ted", "from": "borek", "to": "strasidlo-na-sovinci/vendelin"} (See whether Borek can reach Vendelín this turn.)
      H3 to Q6: 45 feet in a straight line.
      Movement needed to walk there: 45 feet, counting difficult ground and opening doors, ignoring creatures.
      Line of sight: clear, but with possible cover: lapka-1 at I3, obstacle at J4, obstacle at K4.

**DM:**

> Venca doběhne k Borkovi, zvedne štít a krátce sekne. Lapkovi vypadne šavle z ruky a svalí se vedle svého kamaráda. **První rána v životě a hned zásah, Honzo!**
> 
> **I ty si vyber:** je lapka mrtvý, nebo taky jen spí?
> 
> Zlatý zub zůstal sám. Rozběhne se k zadní zdi, zatáhne za kámen a kus zdi se se skřípěním otevře. **Tajná chodba!** Zavane z ní déšť a je slyšet potok.
> 
> Jenže místo aby utekl, ohlédne se. „Matěji! Pojď, honem!“
> 
> Kluk mezi bednami se ani nehne. Tiskne k sobě prostěradlo a kouká na Borkův meč. „Strejdo... já se tam bojím. Je tam tma.“
> 
> Zlatý zub zaváhá.
> 
> **Borku, jsi na řadě!** Je od tebe asi 14 metrů, mečem na něj teď nedosáhneš. Můžeš třeba:
> - popoběhnout a hodit po něm **oštěp**,
> - běžet naplno a být hned u něj, ale už bez útoku,
> - něco na něj zavolat, vždyť mu jde o toho kluka.
> 
> K tomu můžeš použít **druhý dech** a vrátit si část životů, ten tě o nic z toho nepřipraví.

*Honza privately (fun 4):* The scared kid with the bedsheet got to me, and I don't want Kuba chucking a spear near him.

*Bára privately (fun 5):* The scared kid and his hesitating uncle make this much more interesting than just a fight, and I hope we talk it out.

*Kuba privately (fun 5):* The gold tooth guy is getting away, so I throw something at him, and free health is free health.

### Round 1.11

Honza: spi. a kubo bacha na toho kluka, je to jen dite
Bára: boreku neublizujte tomu klukovi!! je chudak vydeseny
Kuba: hazim po nem ostep
a ten dech taky beru

- #43 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "borek", "at": "M5"}]} (Borek runs around the table to get within javelin range.)
      Saved sklep-ted.
      borek (1): H3 -> M5

- #44 `roll` {"rolls": [{"dice": "1d10+1", "reason": "Borek's Second Wind: hit points regained, up to his maximum of 12."}]}
      1d10+1 = 11 (dice: 10).

- #45 `write_page` {"page": "lapka-2", "summary": "Lapka z Vendelínovy party. Má šíp ve stehně, Venca ho srazil, žije a je v bezvědomí."} (Honza chose to leave him alive.)
      Changed lapka-2.

- #46 `update_stats` {"page": "borek", "set": {"hp": 12}, "add": {"resources.second_wind": -1}} (Second Wind healed 11, which fills him up to 12.)
      Borek: hp: 6 -> 12; resources.second_wind: 2 -> 1

- #47 `roll_action` {"actions": [{"kind": "attack", "actor": "borek", "target": "strasidlo-na-sovinci/vendelin", "attack": "Javelin", "reason": "Borek throws a javelin at Vendelín in the secret doorway. A hit wounds him, a miss sticks in the wall beside him."}]}
      Borek against Vendelín Kos: Javelin, 7+5 = 12 against AC 12: hit. Damage: 5 (5 piercing from 1d6+3: 2). strasidlo-na-sovinci/vendelin hp: 11 -> 6, saved.

- #48 `roll` {"rolls": [{"dice": "1d6+3", "reason": "Borek's Savage Attacker: second damage roll for the javelin; the better of this and 5 counts."}]}
      1d6+3 = 8 (dice: 5).

- #49 `fight` {"action": "next"} (Borek's turn is over.)
      Round 2.
      - 21 Borek (borek): HP 12/12, AC 16
      > 19 Františka (frantiska): HP 10/10, AC 14
      - 19 Lapka 1 (lapka-1): HP 0/11, AC 12, unconscious; Lapka 2 (lapka-2): HP 0/11, AC 12, unconscious
      - 10 Venca (venca): HP 12/12, AC 18
      - 8 Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 6/11, AC 12
      It is the turn of Františka. Resolve this turn only, then call next.

- #50 `update_stats` {"page": "strasidlo-na-sovinci/vendelin", "set": {"hp": 3}} (Borek's better damage roll was 8, not 5.)
      Vendelín Kos: hp: 6 -> 3

**DM:**

> Borek se zhluboka nadechne, narovná se a rameno ho skoro přestane bolet. Druhý dech zabral naplno, **má zase všech 12 životů**.
> 
> Pak oběhne stůl, napřáhne se a hodí. Oštěp prosviští kolem beden a zasáhne Zlatého zuba do boku. Ten vykřikne a chytí se kamenného rámu tajných dveří. Kostkovaná vesta mu rudne a je vidět, že další ránu už nevydrží.
> 
> „Strejdo!“ vyjekne kluk. Prostěradlo mu vypadne z rukou a na jeho rohu je vyšitý nápis *Hospoda Sovinec*.
> 
> Zlatý zub kouká na kluka, na chodbu za sebou, na Borka. Pořád by mohl utéct, stačí mu pár kroků do tmy.
> 
> **Fando, jsi na řadě!** Stojíš vzadu u sudů s lukem v ruce a máš na něj čistý výhled. Můžeš vystřelit, ale šíp ho v tomhle stavu nejspíš zabije. Nebo na něj můžeš zavolat, ať se vzdá, uklidnit toho kluka, anebo zkusit něco po svém.
> 
> Co uděláš?

*Honza privately (fun 4):* I'm properly into it now and don't want the uncle killed in front of the kid.

*Bára privately (fun 5):* This is my favourite moment: I get to calm the kid with food instead of killing his uncle.

*Kuba privately (fun 4):* Spear landed and I got my health back, so I'm happy to threaten him while the others fuss over the kid.

### Round 1.12

Honza: nestrilej uz, at se vzda
Bára: nestrilim! hele vzdej to, klukovi nic neudelame a das nam ten klic.. Mates pojd ke me, mam knedlik
Kuba: vzdej se nebo dostanes dalsi

- #51 `fight` {"action": "end"} (Vendelín surrenders for Matěj's sake; nobody is dead.)
      The fight is over after 2 rounds.
      Still in the notes:
      - Borek (borek): HP 12/12, AC 16
      - Františka (frantiska): HP 10/10, AC 14
      - Lapka 1 (lapka-1): HP 0/11, AC 12, unconscious
      - Lapka 2 (lapka-2): HP 0/11, AC 12, unconscious
      - Venca (venca): HP 12/12, AC 18
      - Vendelín Kos (strasidlo-na-sovinci/vendelin): HP 3/11, AC 12
      If it applies: clear conditions that ended with the fight; write what became of the creatures that remain; move those who leave the map hospoda-ted, sklep-ted.

- #52 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "matej", "at": "D5"}, {"op": "place", "page": "strasidlo-na-sovinci/eliska", "at": "I2"}]} (Matěj goes to Fanda and the real ghost appears by the locked north door.)
      Saved sklep-ted.
      matej (7): N3 -> D5
      strasidlo-na-sovinci/eliska (8) at I2

- #53 `write_page` {"page": "strasidlo-na-sovinci/vendelin", "append": "\n\n**Ve hře:** Prohrál boj ve sklepě a kvůli Matějovi se vzdal, je zraněný. Vrátil hrdinům železný klíč od sklepa. Hrdinové slíbili, že Matějovi neublíží. Jméno ani kupce zatím neprozradil. Tajná chodba k potoku je otevřená."} (Record the surrender.)
      Changed strasidlo-na-sovinci/vendelin.

- #54 `write_page` {"page": "strasidlo-na-sovinci/eliska", "append": "\n\n**Ve hře:** Poprvé se hrdinům ukázala ve sklepě hned po boji, u zamčených severních dveří. O klíči od sklepa řekla: „To není můj klíč.“ Její klíč je pořád v nejmenší bedně."} (Record her first appearance.)
      Changed strasidlo-na-sovinci/eliska.

- #55 `write_page` {"page": "matej", "append": "\n\n**Ve hře:** Fanda ho nalákala na knedlík a stojí u ní. Hrdinové viděli prostěradlo s nápisem hospody."} (Record where Matěj stands with the heroes.)
      Changed matej.

**DM:**

> Matěj popotáhne. „Knedlík?“ Podívá se na strejdu, pak na Fandu, a rozběhne se přes celý sklep rovnou k ní. Zůstane stát vedle půlčice, která je menší než on, a kouše do knedlíku, jako by týden nejedl.
> 
> Zlatý zub se za ním dívá a ramena mu klesnou. Šavle zařinčí o podlahu.
> 
> „Dobře. Dobře! Vzdávám se. Hlavně klukovi nic nedělejte, on za nic nemůže. Já ho nutil strašit.“ Sesune se podél zdi, vyloví z vesty železný klíč a hodí ho Borkovi k nohám. „Tady máte. Od sklepa.“
> 
> **Vyhráli jste!** Falešné strašidlo jí knedlík a nikdo neumřel.
> 
> Jenže pak plamen v lucerně zmodrá.
> 
> Je najednou taková zima, že vám jde pára od pusy. Rozlité víno na stole s praskáním zamrzne. A odněkud zblízka se ozve tichý pláč.
> 
> „To... to nejsem já,“ zašeptá Matěj a chytí Fandu za rukáv.
> 
> U starých dveří v boční zdi stojí dívka v noční košili, asi dvanáctiletá. Je skrz ni vidět zeď. Boty nemá. Kouká na železný klíč na zemi a pomalu zavrtí hlavou.
> 
> „To není... *můj* klíč.“
> 
> Zlatý zub zbledne jako to prostěradlo. „Ta k nám nepatří,“ vydechne.
> 
> **Co uděláte?**

*Honza privately (fun 5):* The twist with a real barefoot ghost girl totally hooked me, and I really want to know what her key opens.

*Bára privately (fun 5):* A real ghost right after the fake one gave me chills, and it's a brilliant twist I really want to follow.

*Kuba privately (fun 4):* A real ghost is a great twist, though I'm not sure swinging at a little girl is allowed or would even work.

### Round 1.13

Honza: ty voe ona je prava 😳 dam dolu stit at se neboji.. a kterej klic je teda tvuj? pomuzem ti ho najit
Bára: aaa do haje.. schovam se za vencu s Matejem. ale pak se ji zeptam: a kde mas teda ten svuj klic? nebo chces knedlik?
Kuba: wtf
jde to vubec prastit?

**DM:**

> **Kubo,** Borek je voják a pozná to: meč by jí prošel jako mlhou. Hlavně ale na nikoho neútočí. Jen pláče.
> 
> Venca položí štít na zem. Dívka přestane vzlykat a dlouze se na něj podívá, jako by na ni sto let nikdo nepromluvil hezky.
> 
> „Eliška,“ řekne pomalu, jako by to slovo hledala. „Já jsem... Eliška.“
> 
> Pak se podívá na Fandu, která vykukuje zpoza Vency, a na knedlík. Natáhne k němu ruku a prsty jím projdou skrz. Skoro se usměje. „Voněl... tatínkovi.“
> 
> „Můj klíč je stříbrný. Je na něm sova. Tatínek říkal: zamkni bránu, než půjdeš spát.“ Hlas se jí zachvěje. „Nosila jsem ho. A oni ho vzali. Nemůžu spát.“
> 
> Zvedne průsvitnou ruku a ukáže dozadu, na hromadu beden s kradeným zbožím. Přímo na tu **nejmenší**, úplně vespod.
> 
> Všichni se otočíte na Zlatého zuba.
> 
> „No co!“ zamumlá. „Ležel ve zdi, myslel jsem, že je to obyčejné stříbro! Za pět zlatých!“ Zuby mu cvakají a není to jen zimou. „Dejte jí ho, proboha, ať už jde!“
> 
> Bedna je zatlučená hřebíky a na ní stojí dvě větší. Eliška čeká.
> 
> **Co uděláte?** A nezapomeňte, že Zlatý zub sedí hned vedle otevřené tajné chodby.

*Honza privately (fun 5):* I'm fully invested now and Eliška is getting her owl key back.

*Bára privately (fun 5):* Eliška is sad and sweet, and getting her key back is exactly the job for my thief.

*Kuba privately (fun 4):* There's a nailed-shut crate, which is finally something I'm allowed to hit, and I didn't really register the bit about the guy escaping.

### Round 1.14

Honza: jdu odhazet ty bedny. kubo hlidej zubate at nezdrhne
Bára: jdu pro ten klic! kluci sundejte ty bedny, ja to vypacim.. a nekdo hlidejte zubate
Kuba: bednu beru ja
rozsekam ji

- #56 `roll` {"rolls": [{"dice": "1d20+1", "target": 13, "reason": "Nobody guards Vendelín while all three are busy with the crates. Success: he slips into the tunnel and they only notice once he is gone. Failure: they catch him creeping away and can still react."}]}
      1d20+1 = 8 (dice: 7). Failure against 13.

- #57 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "borek", "at": "N3"}, {"op": "place", "page": "venca", "at": "N2"}, {"op": "place", "page": "frantiska", "at": "O4"}, {"op": "place", "page": "matej", "at": "N4"}]} (All three heroes go to the crates and Matěj follows Fanda.)
      Saved sklep-ted.
      borek (1): M5 -> N3
      venca (2): G4 -> N2
      frantiska (3): C5 -> O4
      matej (7): D5 -> N4

- #58 `write_page` {"page": "strasidlo-na-sovinci/klic", "append": "\n\n**Ve hře:** Borek rozsekal nejmenší bednu a klíč má v ruce Fanda. Eliška ho sama neudrží, někdo jím musí otočit mezi sloupy brány nahoře."} (Fanda now holds the key.)
      Changed strasidlo-na-sovinci/klic.

- #59 `edit_map` {"map": "sklep-ted", "changes": [{"op": "place", "page": "strasidlo-na-sovinci/vendelin", "at": "R6"}]} (Vendelín is caught creeping into the tunnel doorway.)
      Saved sklep-ted.
      strasidlo-na-sovinci/vendelin (6): Q6 -> R6

**DM:**

> Venca odhází horní bedny, jako by v nich bylo peří. Fanda se natáhne pro páčidlo...
> 
> **KŘACH!** Borek je rychlejší. Z bedny jsou třísky a z pilin vypadne velký stříbrný klíč s vyrytou sovou. Fanda ho chytí, než dopadne na zem. Je studený jako rampouch.
> 
> A v tu chvíli slyší Elišku docela jinak, jasně a zblízka, přímo v hlavě: *„To je on. To je on! Prosím... já ho neudržím. Musíš zamknout ty. Brána je nahoře, mezi těmi dvěma sloupy.“*
> 
> Těmi sloupy jste dnes večer proběhli, když jste utíkali před bouřkou. Žádná brána už v nich dávno není. Ale Eliška se na Fandu dívá s takovou nadějí, že to možná vůbec nevadí.
> 
> „Strejdo?“ ozve se Matěj. „Kam jdeš?“
> 
> Všichni se otočíte. Zubatého nikdo nehlídal! Drží se za bok, jednou nohou je už v tajné chodbě a ztuhne jako kluk přistižený u spíže.
> 
> „Já? Jen... na vzduch,“ usměje se křivě.
> 
> Je zraněný a pomalý, takže ho ještě chytíte, když budete chtít. Nebo ho můžete nechat běžet.
> 
> **Venco a Borku,** co uděláte s ním? **Fando,** klíč máš v ruce ty. Co s ním uděláš?

*Honza privately (fun 5):* He's not ditching that kid, not on my watch, and then we go lock Eliška's gate.

*Bára privately (fun 5):* This is a lovely, spooky finale and my character gets to be the one who lets Eliška rest.

*Kuba privately (fun 5):* The sneaky guy tried to leave on my watch, so he gets a punch in the gold tooth, and I'm having a great time.

### Round 1.15

Honza: chytim ho za vestu. nikam strejdo, mas tu kluka
Bára: bezim nahoru k tem sloupum a zamknu!! bojim se jak svine ale jdu.. Elisko pojd se mnou
Kuba: kam jako 😤
chytnu ho a dam mu pesti do toho zubu

- #60 `update_stats` {"page": "strasidlo-na-sovinci/vendelin", "set": {"hp": 1}, "add": {"conditions": "grappled"}} (Venca holds him and Borek's punch costs him the gold tooth.)
      Vendelín Kos: hp: 3 -> 1; conditions: ["grappled"]

- #61 `write_page` {"page": "campaign", "append": "\n\n**Sklep vyřešen:** Hrdinové porazili partu (oba lapkové v bezvědomí ve sklepě, nikdo nezemřel). Vendelín zkusil utéct, Venca ho chytil a Borek mu vyrazil zlatý zub. Fanda otočila Eliščiným klíčem mezi sloupy brány a závora zapadla. Eliška usíná a loučí se s Fandou. Zbývá: odměna od Doroty, co s partou a s Matějem, kradené zboží a jeho kupec, zamčené dveře ve sklepě, za kterými klepe. Pak 2. úroveň."} (The main events of the story have just been settled.)
      Changed campaign.

**DM:**

> Venca ho čapne za vestu a zvedne, až mu nohy zaplavou ve vzduchu. „Pánové, dohodneme s...“
> 
> **BUM.** Borkova pěst mu větu utne v půlce. Zlatý zub vyletí, dvakrát se odrazí od podlahy a dokutálí se Matějovi k nohám. Už to není Zlatý zub. Je to prostě Vendelín a visí Vencovi v ruce jako mokré prádlo.
> 
> „Au,“ řekne. „Dobfe. Už nikam nejdu.“
> 
> ---
> 
> Fanda zatím letí po schodech, chodbou a kolem Doroty, které upadne naběračka. Srdce jí buší až v krku, ale běží. Baryk utíká za ní. A vedle nich se bez jediného kroku vznáší Eliška.
> 
> Venku leje. Fanda doběhne mezi oba sloupy, natáhne ruku s klíčem do prázdna a otočí.
> 
> ***Cvak.***
> 
> Zazní to hluboce a těžce, jako když zapadne obrovská závora. Na jediný úder srdce mezi sloupy opravdu stojí brána, vysoká a stříbrná. Pak zmizí a s ní i bouřka. Mraky se roztrhnou a na nádvoří zasvítí měsíc.
> 
> Eliška si zívne. Úplně obyčejně, jako každé unavené dítě.
> 
> „Je zamčeno,“ zašeptá. „Tatínek bude rád.“ Začíná blednout. Baryk si k ní lehne a položí hlavu na tlapy. „Ty ses bála. A stejně jsi šla.“ Podívá se na Fandu. „Řekneš mi něco, než usnu?“
> 
> **Fando, co jí řekneš?**
> 
> **Venco a Borku,** vy máte dole Vendelína, dva spící lapky, Matěje a hromadu kradených věcí. Co s nimi? Jestli se chcete Vendelína na něco zeptat, teď vám poví všechno.

*Honza privately (fun 5):* This got genuinely lovely, and I want the kid to end up somewhere warm with food.

*Bára privately (fun 5):* That was genuinely touching, and it's the best moment of the game for me since I went in scared and it mattered.

*Kuba privately (fun 5):* That punch was the highlight of the night, and now I want to know if there's loot.

### Round 1.16

Honza: svazem je a zavolame dorotu. kluk at zustane u ni, dostane gulas. za nic nemuze
Bára: dobrou noc Elisko, uz je zamceno, muzes spat.. a tatinek bude na tebe pysnej. ja ti tu necham knedlik 🥺
Kuba: BUM 😂
svazeme je. a kde mas prachy vendo

- #62 `read_page` {"pages": ["stories:vlci-zima/hrdinove-2-urovne"]} (The haunting is over, so the heroes reach level 2.)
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

- #63 `update_stats` {"page": "borek", "set": {"level": 2, "hp": 20, "max_hp": 20, "resources.action_surge": 1}} (Level 2 after ending the haunting.)
      Borek: hp: 12 -> 20; level: 1 -> 2; max_hp: 12 -> 20; resources.action_surge: null -> 1

- #64 `update_stats` {"page": "venca", "set": {"level": 2, "hp": 20, "max_hp": 20, "resources.action_surge": 1}} (Level 2 after ending the haunting.)
      Venca: hp: 12 -> 20; level: 1 -> 2; max_hp: 12 -> 20; resources.action_surge: null -> 1

- #65 `update_stats` {"page": "frantiska", "set": {"level": 2, "hp": 17, "max_hp": 17}} (Level 2 after ending the haunting.)
      Františka: hp: 10 -> 17; level: 1 -> 2; max_hp: 10 -> 17

- #66 `write_page` {"page": "borek", "append": "\n\n**2. úroveň:** Action Surge (příval akce), jednou za odpočinek akce navíc. Tactical Mind: nepovedené ověření vlastnosti smí vylepšit o 1d10 za druhý dech."} (New level 2 abilities.)
      Changed borek.

- #67 `write_page` {"page": "venca", "append": "\n\n**2. úroveň:** Action Surge (příval akce), jednou za odpočinek akce navíc. Tactical Mind: nepovedené ověření vlastnosti smí vylepšit o 1d10 za druhý dech."} (New level 2 abilities.)
      Changed venca.

- #68 `write_page` {"page": "frantiska", "append": "\n\n**2. úroveň:** Cunning Action (mazaná akce): každý tah smí bonusovou akcí sprintovat, odpoutat se nebo se schovat.\n\nNese [[strasidlo-na-sovinci/klic]]."} (New level 2 ability and the key she carries.)
      Changed frantiska.

- #69 `write_page` {"page": "strasidlo-na-sovinci/eliska", "summary": "Duch dcery dávného správce Sovince. Fanda za ni zamkla bránu a Eliška konečně v klidu usnula."} (Eliška is at rest now.)
      Changed strasidlo-na-sovinci/eliska.

- #70 `write_page` {"page": "strasidlo-na-sovinci/klic", "summary": "Stříbrný klíč se sovou, má ho Fanda. Potichu cinkne, když někde blízko straší. Teď cinkl u zamčených dveří ve sklepě."} (The key now belongs to the heroes.)
      Changed strasidlo-na-sovinci/klic.

- #71 `write_page` {"page": "matej", "summary": "Vendelínův synovec, který dělal falešné strašidlo. Hrdinové se za něj přimluvili a Dorota si ho nechala v kuchyni."} (Matěj has a new home.)
      Changed matej.

- #72 `write_page` {"page": "strasidlo-na-sovinci/vendelin", "summary": "Pašerák, který nechával v hospodě strašit. Poražený, bez zlatého zubu, svázaný ve sklepě čeká na rychtáře.", "append": "\n\n**Po boji:** Svázaný i s oběma lapky. Prozradil 30 zlatých v botě a kupce: žena v zeleném kabátě, jméno nezná, přijde pro zboží za tři dny v noci k potoku."} (He is tied up and has told what he knows.)
      Changed strasidlo-na-sovinci/vendelin.

- #73 `write_page` {"title": "Sezení 1", "type": "session", "summary": "Hrdinové vyhnali falešné strašidlo, uspali Elišku a postoupili na 2. úroveň. Ve sklepě teď klepe něco za zamčenými dveřmi.", "text": "**Co se stalo:** Borek vykopl dveře do sklepa, hrdinové porazili [[strasidlo-na-sovinci/vendelin]] a dva lapky, nikdo nezemřel. Fanda zamkla bránu klíčem a [[strasidlo-na-sovinci/eliska]] usnula. [[matej]] zůstává u [[strasidlo-na-sovinci/dorota]].\n\n**Kde jsou:** Ve sklepě s Dorotou, asi v 11 večer. Ve společné kase mají 50 zlatých (20 od Doroty, 30 z Vendelínovy boty), ještě nerozdělených. Klíč má Fanda.\n\n**Nevyřešené:** Zamčené dveře v severní zdi sklepa, na které něco třikrát zaklepalo, a klíč přitom cinkl. Žena v zeleném kabátě si za tři dny v noci přijde k potoku pro kradené zboží. Komu zboží patří. Partu má odvést rychtář.\n\n**Co dál:** Hráči si vybírají, jestli otevřou dveře hned, nebo příště."} (The story reached its end and the group may stop here.)
      Created sezeni-1.

- #74 `update_stats` {"page": "campaign", "set": {"end_of_session.level.answer": "Sezení 1: všichni na 2. úrovni, stránky upravené, hráčům řečeno."}} (The level check is settled.)
      Strašidlo na Sovinci: end_of_session.level.answer: "" -> "Sezení 1: všichni na 2. úrovni, stránky upravené, hráčům řečeno."

**DM:**

> „Pyšný...“ zopakuje Eliška. Stočí se na kamenech vedle Baryka, zavře oči a usměje se. „Dobrou noc, Fando.“
> 
> Pak už je tam jen měsíční světlo, pes a půlka knedlíku. Po stu letech konečně spí. A klíč, který Fandě zůstal v ruce, poprvé není studený.
> 
> ---
> 
> Venca s Borkem mezitím sváží partu jako roládu. „Prachy? V levé botě,“ zahuhlá Vendelín. Je tam **30 zlatých**. „To zboží měla za tři dny v noci vyzvednout u potoka jedna ženská v zeleném kabátě. Jméno neřekla. Oči měla divný.“
> 
> Dorota sejde dolů, uvidí Vendelína a zrudne. „Ty! Dva týdny mi tu piješ pivo a radíš, ať to prodám!“ Ráno si pro partu přijde rychtář. Pak si všimne Matěje a změkne. „Pojď, ty strašidlo. Máš hlad? V kuchyni potřebuju pomocníka.“ A vám odpočítá slíbených **20 zlatých**. Dohromady máte padesát.
> 
> **V hospodě je klid a všichni postupujete na 2. úroveň! 🎉**
> - **Borek a Venca:** 20 životů a **příval akce**. Jednou za odpočinek uděláte ve svém tahu dvě akce místo jedné.
> - **Fanda:** 17 životů a **mazaná akce**. V každém tahu se navíc stihneš schovat, sprintovat nebo se bezpečně stáhnout.
> 
> Fanda se vrátí do sklepa k ostatním. Dorota právě nalévá pivo, když klíč v její kapse tiše *cinkne*.
> 
> A na staré zamčené dveře v boční zdi něco zevnitř zaklepe.
> 
> *Ťuk. Ťuk. Ťuk.*
> 
> „Ty se nikdy neotvíraly,“ zašeptá Dorota.
> 
> **Co uděláte?** Můžeme jít hned dál, nebo to tady utnout a nechat si dveře na příště. Všechno mám zapsané.

*Honza privately (fun 5):* I came in as the guy who got talked into it and now I honestly can't wait to find out what's knocking behind that door.

*Bára privately (fun 5):* A great session with a touching ending and a perfect cliffhanger, and I'd definitely play again.

*Kuba privately (fun 5):* I had a really good time: crit, punch, loot, level up, and now something knocking that I hopefully get to hit twice.

### Round 1.17

Honza: ty voe to me bavilo vic nez sem cekal 😂 dvere nechame na priste. kdy hrajem?
Bára: nechme to na priste!! to bylo super :D ale Fanda jeste prilozi ucho ke dverim a sepne: kdo tam je?
Kuba: level up 💪
otevrete to, mam dve rany

- #75 `write_page` {"page": "sezeni-1", "append": "\n\n**Úplný konec:** Fanda přiložila ucho ke dveřím a zeptala se, kdo tam je. Hluboký hlas odpověděl: „Už usnula? Ta malá, co nás zamkla?“ Skončili jsme přesně tady, dveře jsou zavřené. Hráči chtějí pokračovat, Kuba (Borek) je chce hned vyrazit. Termín není domluvený. Honzu první hra bavila víc, než čekal.\n\n**Příště začít:** Fanda u dveří, hlas právě domluvil. Rozhodnout, co je za nimi („nás“, takže jich je víc) a jestli Eliška zamykala schválně. Žena v zeleném kabátě přijde za tři dny."} (The group stops here, so the cliffhanger must be saved.)
      Changed sezeni-1.

- #76 `write_page` {"page": "strasidlo-na-sovinci/dorota", "summary": "Hospodská na Sovinci, vděčná hrdinům. Vyplatila jim 20 zlatých, mají u ní nocleh a guláš do konce života. Ujala se Matěje."} (Her page should say how things are now.)
      Changed strasidlo-na-sovinci/dorota.

- #77 `update_stats` {"page": "campaign", "set": {"end_of_session.changed_pages.answer": "Sezení 1: Dorota, Eliška, Vendelín, Matěj, klíč i lapkové upraveni.", "end_of_session.heroes.answer": "Sezení 1: životy plné na 2. úrovni, Borek má 1 druhý dech ze 2 a hodil 1 oštěp (leží ve sklepě). 50 zlatých je společných, nerozdělených.", "end_of_session.next_time.answer": "Sezení 1: vše na stránce sezeni-1."}} (Finish the end-of-session checklist.)
      Strašidlo na Sovinci: end_of_session.changed_pages.answer: "" -> "Sezení 1: Dorota, Eliška, Vendelín, Matěj, klíč i lapkové upraveni."; end_of_session.heroes.answer: "" -> "Sezení 1: životy plné na 2. úrovni, Borek má 1 druhý dech ze 2 a hodil 1 oštěp (leží ve sklepě). 50 zlatých je společných, nerozdělených."; end_of_session.next_time.answer: "" -> "Sezení 1: vše na stránce sezeni-1."

**DM:**

> Fanda přitiskne ucho k ledovému dřevu. „Kdo tam je?“
> 
> Ťukání přestane. Dlouho nic. Pak se zpoza dveří ozve hluboký hlas, docela blízko, jako by měl ucho přitisknuté z druhé strany:
> 
> „*Už usnula? Ta malá... co nás zamkla?*“
> 
> Baryk zakňučí a zaleze pod schody.
> 
> **...a tady to pro dnešek utneme. 😈**
> 
> Borku, meč si zatím nabruš, dvě rány se ti budou hodit. Ty dveře čekají na tebe.
> 
> Honzo, to mám radost! Na poprvé skvělé: jednou ranou jsi srazil lapku, kryl jsi kamaráda a před duchem jsi jako jediný odložil štít. A Báro, že jeden knedlík získá psa i falešné strašidlo a ještě dojme ducha, to jsem fakt nečekal.
> 
> **Kdy hrajeme?** To je na vás, já můžu kdykoli. Domluvte se tady a pak stačí napsat, že chcete pokračovat na Sovinci. Začneme přesně u těch dveří.
> 
> Do té doby si můžete rozmyslet:
> - Jak si rozdělíte těch 50 zlatých?
> - Komu vrátíte kradené obrazy, hedvábí a stříbrné lžíce?
> - Počkáte si za tři dny u potoka na ženskou v zeleném kabátě?
> 
> Díky za hru a dobrou noc! 🦉🗝️

*Honza privately (fun 5):* That cliffhanger is mean in the best way, and I'm genuinely in for next time.

*Bára privately (fun 5):* I loved it, especially the dog, the dumpling and Eliška, and that last voice gave me proper shivers.

*Kuba privately (fun 5):* Genuinely enjoyed it, mostly the crit, the punch and the box, and I'd come back to find out what I get to hit behind that door.

### Round 1.18

Honza: dik bylo to super, dobrou 👍
Bára: to bylo mega!! v sobotu muzu.. a cinknu si o ten knedlik :D dobrou 🦉
Kuba: dik bylo to super
v patek? zlato napul na tri a ten mec nabrousim 😎

Bára: hele za 10 min musime koncit

- #78 `update_stats` {"page": "borek", "add": {"gold": 16}} (Kuba's proposal: the gold is split three ways.)
      Borek: gold: 14 -> 30

- #79 `update_stats` {"page": "venca", "add": {"gold": 16}} (Kuba's proposal: the gold is split three ways.)
      Venca: gold: 14 -> 30

- #80 `update_stats` {"page": "frantiska", "add": {"gold": 16}} (Kuba's proposal: the gold is split three ways.)
      Františka: gold: 8 -> 24

- #81 `write_page` {"page": "sezeni-1", "append": "\n\n**Zlato rozděleno:** Na Kubův návrh každý 16, 2 zlaté zbyly ve společné kase (nahrazuje nerozdělených 50 výše). Termín: Bára může v sobotu, Kuba navrhl pátek, Honza se nevyjádřil."} (Record the split and the open question of the date.)
      Changed sezeni-1.

- #82 `update_stats` {"page": "campaign", "set": {"end_of_session.heroes.answer": "Sezení 1: životy plné na 2. úrovni, Borek má 1 druhý dech ze 2 a hodil 1 oštěp (leží ve sklepě). Zlato rozděleno po 16, 2 zlaté ve společné kase."}} (The gold is no longer undivided.)
      Strašidlo na Sovinci: end_of_session.heroes.answer: "Sezení 1: životy plné na 2. úrovni, Borek má 1 druhý dech ze 2 a hodil 1 oštěp (leží ve sklepě). 50 zlatých je společných, nerozdělených." -> "Sezení 1: životy plné na 2. úrovni, Borek má 1 druhý dech ze 2 a hodil 1 oštěp (leží ve sklepě). Zlato rozděleno po 16, 2 zlaté ve společné kase."

**DM:**

> V pohodě, Báro, máme hotovo a všechno je uložené, můžete klidně skončit hned.
> 
> **Zlato** jsem rozdělil na tři: každý má 16 a dva zlaté zbyly ve společné kase. Fanda by za ně jistě věděla o nějakém knedlíku.
> 
> **Termín** ještě domluvte: Kuba navrhuje pátek, Bára může v sobotu. Honzo, kdy se to hodí tobě?
> 
> Dobrou noc všem! A kdyby v noci něco zaťukalo, radši neotvírejte. 🦉

*Honza privately (fun 4):* Great session, and now it's just the boring scheduling bit, but I do want to come back.

*Bára privately (fun 4):* I'm genuinely keen to come back, and only the date is left to sort out.

*Kuba privately (fun 4):* Fun night, and I'm fine with whatever day as long as that door gets opened.

### Round 1.19

Honza: v patek nwm, spis sobota
Bára: patek asi taky dam.. honzo?
Kuba: sobota taky jde

- #83 `write_page` {"page": "sezeni-1", "append": "\n\n**Termín domluven:** sobota, vyhovuje všem třem (nahrazuje nejasný termín výše). Hodinu si ještě neřekli."} (The group settled on Saturday.)
      Changed sezeni-1.

**DM:**

> Takže **sobota**, ta vyhovuje všem třem. 🎉
> 
> Hodinu si ještě domluvte mezi sebou. Já se sám připomenout neumím, tak ať někdo v sobotu napíše sem, že jdeme na Sovinec, a hned začneme.
> 
> Mějte se a v sobotu u dveří! 🗝️

*Honza privately (fun 4):* I'm actually the one proposing a time now, which says a lot about how much I enjoyed it.

*Bára privately (fun 4):* It was a really good first game and I'm looking forward to Saturday.

*Kuba privately (fun 4):* Looking forward to Saturday, I want to see what's behind that door.

### Round 1.20

Honza: jj v sobotu v 7?
Bára: jj v sobotu! treba v 7? napisu sem :)
Kuba: jj v 7? 👍

Honza: tak jo my jdem. dik

**DM:**

> Platí, v sobotu v 7 a Bára sem napíše. Díky za hru, užijte si zbytek večera! 🦉

### Debrief of session 1

1. **Carried in my head:**
   - Distances and paths. I counted squares by hand to get Borek beside a lapka, Venca to G4 and Borek within javelin range, including the difficult ground and the table. I called `measure` only once.
   - Whose traits apply. I forgot Savage Attacker on Borek's crit and Venca's hit. Borek's crit rolled 2, 2, 2, 6, and Great Weapon Fighting should have made it 18, not 15. Neither slip changed the outcome.
   - Who was guarding Vendelín, who held the dumpling, and what the players already knew.

2. **Always together:**
   - `edit_map` to move, `roll_action`, then `fight next`, on almost every turn. The move had to finish first, so that was two or three rounds of calls.
   - Copying a hero, then rewriting the summary for the player. Levelling up took six calls for three heroes.
   - At the end, many page edits plus the session page and checklist, with the same facts repeated.

3. **Misleading or too much:**
   - Searching for the Protection style returned ten results, none of them the rule.
   - `reveal` copied the secret door onto the live map, although the map should show only what players have seen.
   - `roll_action` didn't mention Borek's traits, though they're on his page.
   - `fight next` repeats everyone's stats each time.

4. **Unchecked or unwritten:**
   - Protection, knocking out and advantage from hiding came from memory, for speed.
   - Borek's punch had no roll. I set Vendelín to 1 HP because the scene was already won.
   - I invented the 30 gold and the woman in green, then wrote them down.
   - The key no longer being cold is not in the notes. Borek's thrown javelin is only in the checklist, and `grappled` is still on Vendelín.

5. **First changes:**
   - Add one turn call: move, act, apply traits, advance, with a warning if the path is too long.
   - Make traits structured data that rolls apply or mention.
   - Hide secrets in `reveal` by default.
   - Add a level-up call, and let one call edit several pages.
