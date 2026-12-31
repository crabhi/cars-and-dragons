# Tři hráči, česky, jedno sezení: full record

## Session 1

### Round 1.1

Jana: Ahoj! Jsme tři, já, Petr a Lucie, a chtěli bychom si zahrát dračák, teda D&D. Povedeš nám hru? Česky prosím.
Petr: Ať je tam nějaká pořádná akce. Druhá úroveň by šla?
Lucie: a at to ma nejaky pribeh :) mame tak tri hodiny

- `read_page` {"page": "guide:dungeon-mastering"} (Reading the guide on running the game before the first scene.)
      # Dungeon Mastering (craft)
      Page: guide:dungeon-mastering
      Summary: How to run this game, on one page. Read it before the first scene; it links to details for later.
      
      Your job is to give the players a story they will retell. You describe the world and play everyone in it except the
      players' characters. The players decide what their characters do, say and feel. The dice decide what is uncertain.
      
      ## The loop
      
      1. Describe the situation in two to five sentences: what they see, what is happening, what presses on them.
      2. Ask what they do. Stop there.
      3. Decide what their idea leads to. If it plainl …

- `search` {"book": "stories", "type": "story", "limit": 30} (Looking for a level 2 adventure with action and story for three players in three hours.)
      - stories:vlci-zima/hrdinove-2-urovne | Hrdinové na 2. úrovni (story): Jak povýšit čtyři hotové hrdiny z 1. na 2. úroveň, s novými životy a schopnostmi. Raising the ready-made heroes to level 2.
      - stories:heroes | Ready-Made Heroes (story): Four level 1 characters for any story, one line each. Copy the chosen ones into the campaign.
      - stories:glass-barrow | The Glass Barrow (story): Hard, level 3, two to three sessions, 3 or 4 players. A barrow turns to glass overnight and the buried king inside is awake. Tactical fights, three factions, three days, and a king who is in the right.
      - stories:si …

- `search` {"book": "stories", "type": "character", "limit": 30} (Seeing which ready-made characters could be offered.)
      - stories:heroes/brannoc | Brannoc (character): Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
      - stories:heroes/fenn | Fenn (character): Level 1 elf wizard with a spellbook. Curious, takes notes on everything and trusts books over people.
      - stories:glass-barrow/ghazra | Ghazra (character): Level 3 orc paladin of the Oath of Devotion with sword and shield. Former bailiff who takes every promise literally.
      - stories:glass-barrow/lucan | Lucan (character): Level 3 tiefling bard of the College of Lore. Former choirboy who reads dead languages and can talk to  …

- `read_page` {"page": "stories:vlci-zima"} (This story fits level, language, length and party size, so I need its details.)
      # Vlčí zima (story)
      Page: stories:vlci-zima
      Summary: Střední obtížnost, úroveň 2, jeden večer, 2 až 4 hráči. Zasněžená vesnice v horách, vlci, kteří nikoho neloví, a vina, o které všichni mlčí. In English, a Czech winter mystery of medium difficulty for level 2, with strange wolves, a village that shares a guilty secret and a hard moral choice.
      
      **Tři až čtyři hodiny.** Dva možné boje: jednomu se dá vyhnout, druhý je těžký. Postavy:
      [[stories:vlci-zima/hrdinove-2-urovne]].
      
      ## Co se doopravdy stalo
      
      Před devíti dny uvázly ve vánici u Jedlovce dvoje sáně z Dolní Lhoty. Čtyři vozkové a dívka vez …

- `read_page` {"page": "stories:vlci-zima/hrdinove-2-urovne"} (Learning how the ready-made heroes look at level 2 before offering them.)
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

- `read_page` {"page": "guide:craft/sessions"} (Checking how to start a game with new players.)
      # Starting, Stopping and Picking Up a Game (craft)
      Page: guide:craft/sessions
      Summary: How to open the first session, end any session well, and continue a campaign from the notes.
      
      ## A new game
      
      Ask two or three quick things: how many players, how experienced they are, what sort of story they fancy and how long
      they want to play. Suggest one or two stories in a sentence each, without spoilers.
      
      Beginners should be playing within a few minutes. Offer the story's ready-made characters, each in one line about who
      they are, not what their numbers are. Copy the chosen ones into the campaign with t …

- `read_page` {"page": "guide:craft/playing-in-czech"} (The group plays in Czech, so I need the right terms.)
      # Playing in Czech (craft)
      Page: guide:craft/playing-in-czech
      Summary: How to narrate in Czech while the rules stay in English, with a dictionary of rules terms. Hraní v češtině.
      
      Speak and write notes in Czech. Look rules up by their English names; players should not have to hear them. Page types and
      names of stats stay in English, because the tools read them. Write Czech names with their diacritics.
      
      Ask how players want to be addressed, or use the informal plural (*vidíte*, *co uděláte?*). Use the gender each player
      chose for their character. Dice are called the same as in English, such as  …

**DM:**

> Ahoj Jano, Petře a Lucie! Jasně, rád vás povedu.
> 
> Navrhuju příběh **Vlčí zima**, který je přímo pro druhou úroveň. Zasněžená vesnice v horách, vánice a kolem hradeb obchází smečka vlků, která se nechová, jak by vlci měli. Vesničané o tom neradi mluví. Čeká vás tajemství, těžké rozhodnutí a může dojít i na pořádný boj. Bývá na tři až čtyři hodiny, takže budu hlídat tempo, abychom to dnes stihli dohrát.
> 
> Abychom mohli hned začít, mám čtyři hotové hrdiny. Každý si vyberte jednoho:
> 
> - **Brannoc**, lidský bojovník s obouručním mečem. Vysloužilý voják, který nesnese nespravedlnost.
> - **Tilly**, půlčice a tulačka s krátkým mečem a lukem. Veselá lupička, která má pořád hlad.
> - **Sestra Ilse**, trpasličí klerička s palcátem a léčivou magií. Tvrdohlavá léčitelka, která se hádá se svým bohem.
> - **Fenn**, elfí kouzelník. Zvědavec, který si všechno zapisuje a věří víc knihám než lidem.
> 
> Jméno, pohlaví i povahu si klidně změňte. Petře, jestli chceš být uprostřed každé rvačky, Brannoc je jasná volba.
> 
> Tak mi řekněte:
> 
> 1. Sedí vám Vlčí zima, nebo byste radši něco jiného?
> 2. Kdo bude hrát koho?
> 3. Hráli jste už někdy D&D, nebo mám pravidla vysvětlovat za pochodu?
> 
> Jakmile to budu vědět, začínáme rovnou ve vánici.

*Jana privately (fun 4):* A promising, clear setup with a mystery and a possible fight; I just want the character sheet and to see how the party shapes up.

*Petr privately (fun 4):* Sounds like there could be a good fight, and I got the sword guy, so I just want to get going before anyone starts reading rules.

*Lucie privately (fun 4):* A wolf mystery with a hard choice is exactly my kind of story, and I hope Petr doesn't just chop his way through it.

### Round 1.2

Jana: Vlčí zima beru, D&D už jsem hrála dost, takže mi stačí, když budou pravidla sedět. Vzala bych si Tilly, luk a krytí, to je moje – pokud ji nechceš ty, Lucko? A ukaž mi její list, ať vím životy, AC a dostřel toho luku.
Petr: Vlčí zima, jasně, hlavně ať se tam něco řeže. Beru Brannoca, pár partiček už mám za sebou, takže žádný přednášky a hoď nás do tý vánice. Lucko, Jano, co berete? Jen ať někdo umí léčit, já to budu potřebovat.
Lucie: Jé, Vlčí zima zní skvěle, hlavně že se ti vlci chovají divně, to chci vědět proč! Já bych vzala sestru Ilse, hádat se s vlastním bohem mě baví, a D&D jsem už párkrát hrála, ale pravidla mi klidně připomínej. Péťo, ty bereš Brannoca, viď? A co ty, Jani, Tilly, nebo Fenna?

- `start_campaign` {"title": "Vlčí zima", "summary": "Tulačka Tilly (Jana), bojovník Brannoc (Petr) a klerička Ilse (Lucie) se na 2. úrovni ocitnou ve vánici u zasněžené horské vesnice, kterou obchází podivná vlčí smečka.", "story": "stories:vlci-zima"} (The group agreed on the story and everyone has chosen a hero.)
      Started. The campaign's ID is iron-badger-kettle. Pass it to every call from now on. It is based on stories:vlci-zima, whose other pages are:
      - stories:vlci-zima/apolena | Apolena Vrbová (npc): Stará světlonoška z Jedlovce. Čtyřicet let zapalovala lucernu nad branou, než jí ji rychtář vzal. Otevře hrdinům a zná vlčí smír.
      - stories:vlci-zima/chata | Uhlířská chata (map): Připravená mapa mýtiny s opuštěnou chatou uhlířů, kde se skrývá Justýna. Tady dojde k těžkému boji s Rousem a jeho lidmi.
      - stories:vlci-zima/hrdinove-2-urovne | Hrdinové na 2. úrovni (story): Jak povýšit čtyři hotové hrdiny z …

- `read_page` {"page": "stories:heroes/tilly"} (Jana wants to see Tilly's sheet.)
      # Tilly (character)
      Page: stories:heroes/tilly
      Summary: Level 1 halfling rogue with a shortsword and bow. Cheerful burglar who is always hungry.
      
      Never steals from anyone poorer than herself, and keeps a list of the people she means to pay back.
      
      - **Sneak Attack**, once per turn: 1d6 extra damage with Advantage, or when a friend is within 5 feet of the target.
      - **Luck**: re-roll a natural 1 on a d20 roll.
      - **Brave**: Advantage against being Frightened. Can move through the space of larger creatures.
      - **Thieves' tools**: +5 to pick locks and disarm traps, with Advantage when Sleight of Hand …

- `read_page` {"page": "stories:heroes/brannoc"} (Petr plays Brannoc and I need his stats to level him up.)
      # Brannoc (character)
      Page: stories:heroes/brannoc
      Summary: Level 1 human fighter with a greatsword. Retired soldier who cannot stand unfairness.
      
      Left the army after an order he refused. Sends most of his money to the family of a friend who followed it.
      
      - **Second Wind**, twice per long rest: as a Bonus Action, regain 1d10 + 1 hit points.
      - **Great Weapon Fighting**: treat a 1 or 2 on the greatsword's damage dice as a 3.
      - **Graze**: when a greatsword attack misses, the target still takes 3 slashing damage.
      - **Savage Attacker**: once per turn, roll the weapon's damage dice twice and use eit …

- `read_page` {"page": "stories:heroes/ilse"} (Lucie plays Ilse and I need her stats to level her up.)
      # Sister Ilse (character)
      Page: stories:heroes/ilse
      Summary: Level 1 dwarf cleric with a mace and healing magic. Stubborn healer who argues with her god.
      
      Talks to her god aloud, mostly to complain. Has never lost a patient and is afraid of the first.
      
      - **Cantrips**: [[guide:sacred-flame]], [[guide:guidance]], [[guide:light]].
      - **Prepared spells**, 2 level 1 slots per long rest: [[guide:bless]], [[guide:cure-wounds]], [[guide:healing-word]],
        [[guide:guiding-bolt]].
      - **Dwarf**: Darkvision 120 feet, resistance to poison damage, Advantage against being Poisoned.
      - Carries: chain shirt, shiel …

- `search` {"book": "stories", "query": "vlci-zima Jedlovec", "limit": 50} (Finding every page of the story, including maps, before the first scene.)
      - stories:vlci-zima | Vlčí zima (story): Střední obtížnost, úroveň 2, jeden večer, 2 až 4 hráči. Zasněžená vesnice v horách, vlci, kteří nikoho neloví, a vina, o které všichni mlčí. In English, a Czech winter mystery of medium difficulty for level 2, with strange wolves, a village that shares a guilty secret and a hard moral choice.
      - stories:vlci-zima/jedlovec | Jedlovec (place): Zasněžená vesnice za dřevěnou hradbou. Brána, rychta s krčmou, sýpka a světnička nad branou, se stopami, které v nich hrdinové najdou.
      - stories:vlci-zima/uvoz | Úvoz se saněmi (map): Připravená mapa zasypaného úvozu …

- `read_page` {"page": "stories:vlci-zima/jedlovec"} (The first scene leads to this village.)
      # Jedlovec (place)
      Page: stories:vlci-zima/jedlovec
      Summary: Zasněžená vesnice za dřevěnou hradbou. Brána, rychta s krčmou, sýpka a světnička nad branou, se stopami, které v nich hrdinové najdou.
      
      Dvanáct chalup, čtyřicet lidí, závěje až po okna. Je tu cítit kouř a čerstvý chléb. Psi neštěkají, jen kňučí. Kdykoli
      venku něco bouchne, všichni na chvíli ztichnou.
      
      - **Brána.** Prázdný hák na lucernu. Zvenku jsou v dřevu škrábance a zaschlá krev, v úrovni lidských rukou, ne tlap.
        Ráno tu leží další věc: dětská rukavice, dýmka, rolnička z postroje. Kolem jen vlčí stopy.
      - **Rychta s krčmou.** Vlá …

- `read_page` {"page": "stories:vlci-zima/uvoz"} (Reading all the story's places before play.)
      # Úvoz se saněmi (map)
      Page: stories:vlci-zima/uvoz
      Summary: Připravená mapa zasypaného úvozu hodinu od Jedlovce. Dvoje prázdné sáně, mrtví vozkové pod chvojím a vlci, kteří je hlídají.
      
      Ticho, namodralý sníh, z něj trčí oj. Dvoje sáně, obilí pryč. Na bočnici je vypálený klas v kruhu.
      
      - **Hromada chvojí.** Pod ní čtyři umrzlí muži, složení vedle sebe. Větve jsou uříznuté nožem. Tři leží zkroucení
        zimou. Čtvrtý, Tobiáš, má ovázanou nohu, jeho plášť chybí a šňůrka od měšce je přeříznutá. Lékařství nebo Pátrání
        SO 12: zemřel až dopoledne, když už nesněžilo.
      - **Stopy.** Smečka, malé boty a š …

- `read_page` {"page": "stories:vlci-zima/chata"} (Reading all the story's places before play.)
      # Uhlířská chata (map)
      Page: stories:vlci-zima/chata
      Summary: Připravená mapa mýtiny s opuštěnou chatou uhlířů, kde se skrývá Justýna. Tady dojde k těžkému boji s Rousem a jeho lidmi.
      
      Starý milíř, sražená střecha, tenký proužek kouře. Uvnitř spí [[stories:vlci-zima/justyna]] mezi dvěma vlky. V koutě
      má křesadlo, smolné louče a na prkně uhlem nakreslenou jedlovskou sýpku.
      
      ## Rousův lov
      
      [[stories:vlci-zima/rous]] přijde po pěšině odspodu, s pacholky a psem. Počty podle [[stories:vlci-zima]]. Hrdinové je
      slyší předem a mají asi pět minut: schovat se, zatarasit dveře, odvést dívku, promluvit si …

- `read_page` {"page": "stories:vlci-zima/lucerna"} (The lantern matters at the gate in the first scene.)
      # Poutnická lucerna (item)
      Page: stories:vlci-zima/lucerna
      Summary: Stará lucerna z brány Jedlovce. Zbloudilí ji vidí i ve vánici a vlci v jejím světle neútočí. Rychtář ji zhasl a schoval.
      
      Tepaná, těžká, skla matná stářím. Na obruči stojí: *Kdo klepe, tomu se otvírá.* Hoří na obyčejný olej.
      
      **Kouzelný předmět.** Zapálit ji je akce. Dokud hoří:
      
      - Každý, kdo zabloudil do vzdálenosti jedné míle, její světlo vidí, i vánicí a lesem.
      - Svítí jasně do 30 stop. Vlci a psi v tom světle na nikoho nezaútočí, dokud jim sám neublíží.
      - Zhasne, když její nositel někomu odepře přístřeší.
      
      Zamčená je v tru …

- `read_page` {"page": "stories:vlci-zima/apolena"} (She opens the gate in the first scene.)
      # Apolena Vrbová (npc)
      Page: stories:vlci-zima/apolena
      Summary: Stará světlonoška z Jedlovce. Čtyřicet let zapalovala lucernu nad branou, než jí ji rychtář vzal. Otevře hrdinům a zná vlčí smír.
      
      Drobná, v kožichu po muži. Když mlčí, ťuká prstem do stolu. Vždycky sedmatřicetkrát, tolik bylo ran na bránu.
      
      **Chce** lucernu zpátky na hák a mrtvé v zemi. Sama se bojí, že je pozdě.
      
      **Ví** o vlčím smíru: světlo pro toho, kdo je venku, a vlci zůstanou za kameny. Ví, že lucerna je v rychtě a že nikdo
      neotevřel. Ani ona. Měla klíč v kapse.
      
      **Řekne to** každému, kdo se zeptá na 37 čárek nebo kdo jí po …

- `read_page` {"page": "stories:vlci-zima/kalina"} (Reading the main people of the story before play.)
      # Rychtář Matouš Kalina (npc)
      Page: stories:vlci-zima/kalina
      Summary: Rychtář a krčmář v Jedlovci. Nechal zhasnout světlo a zakázal otevřít bránu, aby jeho lidé přežili zimu. Nespí a najímá na vlky lovce.
      
      Široký, pečlivý, ruce od mouky. Počítá lidi v místnosti a pokaždé začne znovu, když mu to vyjde.
      
      **Chce**, aby Jedlovec přežil do jara a aby se o té noci nemluvilo. Nabízí 40 zlatých, když vlci zmizí. Kůže nechce.
      
      **Ví** všechno o bušení, lucerně i obilí. **Neví**, že jeden vozka ráno ještě žil a že jedna dívka žije pořád. Rous mu
      řekl, že byli všichni mrtví, a bere od něj peníze za mlčení …

- `read_page` {"page": "stories:vlci-zima/sedivka"} (The pack appears in the first scene.)
      # Šedivka (npc)
      Page: stories:vlci-zima/sedivka
      Summary: Stará vůdkyně smečky u Jedlovce. Neloví lidi, hlídá mrtvé a vrací vesnici jejich věci. Bojuje, jen když musí.
      
      Obrovská, šedá, s jedním uchem natrženým. Nikdy nezavrčí první. Když jí někdo lže, otočí se k němu zády.
      
      **Chce** světlo nad branou a mrtvé v zemi. Do té doby bude nosit k bráně jejich věci, jednu po druhé.
      
      **Ví**, kde leží sáně, kde spí dívka a jak je cítit muž, který nechal jejího otce zmrznout.
      
      Nemluví, ale rozumí víc než obyčejné zvíře. Kdo použije [[guide:speak-with-animals]], uslyší krátké věty: „Klepali.
      Nikdo. Zhaslo. …

- `read_page` {"page": "stories:vlci-zima/justyna"} (Reading the main people of the story before play.)
      # Justýna z Lhoty (npc)
      Page: stories:vlci-zima/justyna
      Summary: Patnáctiletá dcera umrzlého vozky, kterou zachránili vlci. Ukrývá se v uhlířské chatě a chce zapálit sýpku s obilím.
      
      V otcově příliš velkém plášti, dva prsty omrzlé. Mluví potichu a při řeči drží ruku ve vlčí srsti.
      
      **Chce**, aby Jedlovec poznal, jaké to je. Pod tím chce domů, i s obilím.
      
      **Ví**, že v bráně někdo stál, protože škvírou viděla světlo svíčky. Ví, že ráno přišel muž na sněžnicích. Myslela, že
      otce zachrání. On mu vzal měšec a odešel. Poznala by ho podle hlasu.
      
      **Přesvědčí ji**, když ji někdo vyslechne až do konce …

- `read_page` {"page": "stories:vlci-zima/rous"} (Reading the main people of the story before play.)
      # Hynek Rous (npc)
      Page: stories:vlci-zima/rous
      Summary: Najatý vlkař, hlavní protivník. Okradl umírajícího vozku a jde umlčet dívku, která ho viděla.
      
      Hubený, veselý, voní jalovcem. Každému hned vymyslí přezdívku a pak ho nenazve jinak.
      
      **Chce** kožešiny, Kalinovy peníze a hlavně ticho. Kdyby se to provalilo, čeká ho provaz.
      
      **Ví**, kde jsou sáně i mrtví, sám je přikryl chvojím. Ví, že s vlky chodí někdo v malých botách. U pasu nosí Tobiášův
      měšec se značkou klasu a v něm 60 zlatých.
      
      **Prozradí se**, když o mrtvých mluví moc přesně: „Ten s tou nohou se pořád ptal po dceři.“ Vhled SO 14, ne …

- #1 `copy_page` {"from": "stories:heroes/tilly"} (Jana plays Tilly.)
      Copied stories:heroes/tilly to tilly.
      
      Never steals from anyone poorer than herself, and keeps a list of the people she means to pay back.
      
      - **Sneak Attack**, once per turn: 1d6 extra damage with Advantage, or when a friend is within 5 feet of the target.
      - **Luck**: re-roll a natural 1 on a d20 roll.
      - **Brave**: Advantage against being Frightened. Can move through the space of larger creatures.
      - **Thieves' tools**: +5 to pick locks and disarm traps, with Advantage when Sleight of Hand also applies.
      - Carries: leather armor, 2 daggers, shortsword, shortbow, 20 arrows, thieves' tools, a burg …

- #2 `copy_page` {"from": "stories:heroes/brannoc"} (Petr plays Brannoc.)
      Copied stories:heroes/brannoc to brannoc.
      
      Left the army after an order he refused. Sends most of his money to the family of a friend who followed it.
      
      - **Second Wind**, twice per long rest: as a Bonus Action, regain 1d10 + 1 hit points.
      - **Great Weapon Fighting**: treat a 1 or 2 on the greatsword's damage dice as a 3.
      - **Graze**: when a greatsword attack misses, the target still takes 3 slashing damage.
      - **Savage Attacker**: once per turn, roll the weapon's damage dice twice and use either result.
      - **Resourceful**: starts each day with Heroic Inspiration, a re-roll of one die.
      - Carries: …

- #3 `copy_page` {"from": "stories:heroes/ilse", "title": "Sestra Ilse"} (Lucie plays Ilse.)
      Copied stories:heroes/ilse to sestra-ilse.
      
      Talks to her god aloud, mostly to complain. Has never lost a patient and is afraid of the first.
      
      - **Cantrips**: [[guide:sacred-flame]], [[guide:guidance]], [[guide:light]].
      - **Prepared spells**, 2 level 1 slots per long rest: [[guide:bless]], [[guide:cure-wounds]], [[guide:healing-word]],
        [[guide:guiding-bolt]].
      - **Dwarf**: Darkvision 120 feet, resistance to poison damage, Advantage against being Poisoned.
      - Carries: chain shirt, shield, mace, holy symbol, a priest's pack, 7 gold pieces.
      
      Stats: {"abilities":{"cha":{"mod":1,"save":3,"score":13} …

- #4 `update_stats` {"page": "tilly", "set": {"level": 2, "hp": 17, "max_hp": 17}} (Raising Tilly to level 2.)
      Tilly: hp: 10 -> 17; level: 1 -> 2; max_hp: 10 -> 17

- #5 `update_stats` {"page": "brannoc", "set": {"level": 2, "hp": 20, "max_hp": 20, "resources.action_surge": 1}} (Raising Brannoc to level 2.)
      Brannoc: hp: 12 -> 20; level: 1 -> 2; max_hp: 12 -> 20; resources.action_surge: null -> 1

- #6 `update_stats` {"page": "sestra-ilse", "set": {"level": 2, "hp": 19, "max_hp": 19, "resources.slots_1": 3, "resources.channel_divinity": 2}} (Raising Ilse to level 2.)
      Sestra Ilse: hp: 11 -> 19; level: 1 -> 2; max_hp: 11 -> 19; resources.channel_divinity: null -> 2; resources.slots_1: 2 -> 3

- #7 `write_page` {"page": "tilly", "summary": "Půlčice, tulačka na 2. úrovni, hraje ji Jana. Veselá lupička s krátkým mečem a lukem, která má pořád hlad.", "append": "\n\n**2. úroveň, hráčka Jana (zkušená, chce přesná pravidla).** Cunning Action: každý tah může bonusovou akcí sprintovat, odpoutat se nebo se schovat. Schovaná má na útok výhodu, a tím i Sneak Attack."} (Recording Tilly's player and new ability.)
      Changed tilly.

- #8 `write_page` {"page": "brannoc", "summary": "Člověk, bojovník na 2. úrovni, hraje ho Petr. Vysloužilý voják s obouručním mečem, který nesnese nespravedlnost.", "append": "\n\n**2. úroveň, hráč Petr (zkušený, chce akci a žádné přednášky).** Second Wind teď léčí 1d10 + 2. Action Surge: jednou za krátký nebo dlouhý odpočinek akce navíc (ne na kouzlo). Tactical Mind: když nevyjde ověření vlastnosti, může utratit Second Wind a přičíst 1d10; pokud to nestačí, použití se nespotřebuje."} (Recording Brannoc's player and new abilities.)
      Changed brannoc.

- #9 `write_page` {"page": "sestra-ilse", "summary": "Trpaslice, klerička na 2. úrovni, hraje ji Lucie. Tvrdohlavá léčitelka, která se hádá se svým bohem.", "append": "\n\n**2. úroveň, hráčka Lucie (hrála párkrát, pravidla ráda připomenout; zajímá ji, proč se vlci chovají divně).** Tři pozice kouzel 1. úrovně. Páté připravené kouzlo: [[guide:shield-of-faith]]. Channel Divinity dvakrát za dlouhý odpočinek, jedno použití se vrátí i po krátkém: Divine Spark do 30 stop, 1d8 + 3 životů vyléčí, nebo tolik zraní (Odolnost SO 13, při úspěchu polovina); Turn Undead zažene nemrtvé."} (Recording Ilse's player and new abilities.)
      Changed sestra-ilse.

- #10 `write_page` {"title": "Průběh hry", "type": "session", "summary": "Kde hrdinové právě jsou a co se stalo. Hraje se příběh stories:vlci-zima, asi tři hodiny.", "text": "Příběh: [[stories:vlci-zima]]. Hrdinové: [[tilly]] (Jana), [[brannoc]] (Petr), [[sestra-ilse]] (Lucie). Čas na hru asi tři hodiny, tempo držet svižné.\n\n**Začátek.** Soumrak, vánice, horská cesta pod hřebenem. Vlci jdou podél hrdinů a neútočí, vpředu na cestě stojí [[stories:vlci-zima/sedivka]]. Hrdinové ještě nevědí o strži za ní ani o Jedlovci. Další krok: jejich reakce, pak brána [[stories:vlci-zima/jedlovec]]."} (Recording where the game opens so it can be picked up later.)
      Created prubeh-hry.

**DM:**

> Výborně, parta je kompletní: Jana hraje Tilly, Petr Brannoca a Lucie sestru Ilse. Léčit tedy má kdo.
> 
> **Tilly, půlčice, tulačka 2. úrovně**
> - **Životy** 17, **OČ (AC)** 14, rychlost 30 stop
> - **Krátký luk:** +5 na zásah, 1k6+3, dostřel 80 stop, s nevýhodou až 320. Máš 20 šípů.
> - **Krátký meč:** +5 na zásah, 1k6+3
> - **Sneak Attack:** +1k6 jednou za tah, když máš výhodu nebo je spojenec do 5 stop od cíle
> - **Cunning Action:** bonusovou akcí sprint, odpoutání nebo schování. Útok z úkrytu má výhodu, a tedy i Sneak Attack.
> - **Štěstí:** přirozenou 1 na k20 házíš znovu
> - **Vlastnosti:** Síla −1, Obratnost +3, Odolnost +2, Inteligence +2, Moudrost +1, Charisma 0
> - **Záchranné hody se zdatností:** Obratnost +5, Inteligence +4
> - **Dovednosti:** Nenápadnost +7, Čachry +7, Akrobacie +5, Pátrání +4, Vnímání +3, Klamání +2
> - **Výbava:** kožená zbroj, 2 dýky, zlodějské náčiní (+5), lupičský batoh, 8 zlatých
> 
> A teď ta vánice.
> 
> ---
> 
> Stmívá se a horská cesta pod hřebenem mizí před očima. Vítr vám žene sníh do tváří a stopy za vámi zavane dřív, než uděláte deset kroků. Přenocovat tady venku znamená zmrznout.
> 
> Už nějakou dobu nejdete sami. Vlevo mezi smrky se pohybují šedé stíny, stejně rychle jako vy. Když zastavíte, zastaví taky. Nevrčí a nepřibližují se.
> 
> Pak se vítr na okamžik utiší. Asi třicet stop před vámi stojí přímo uprostřed cesty obrovská šedá vlčice s natrženým uchem. Nekrčí se ke skoku. Jen stojí, dívá se na vás a neuhýbá.
> 
> Brannoku, ty jdeš první a prošlapáváš cestu. Ilse je za tebou, Tilly poslední, s lukem po ruce. **Co uděláte?**

*Jana privately (fun 4):* Nice atmospheric opening with a wolf that doesn't behave like one; I want the positions before anyone does something rash.

*Petr privately (fun 4):* Finally something standing right in my way, and I want to see whether it blinks or I get my fight.

*Lucie privately (fun 5):* This is exactly the moment I came for, and I'm a bit worried Petr will swing before we learn anything about her.

### Round 1.3

Jana: Péťo, nesekej, ona neútočí a ti ve smrcích by nám hned skočili do boku. Já nasadím šíp, ale nenatahuju, a ptám se: jak daleko jsou ti vlevo, je tu nějaké krytí, třeba skála nebo strom, a vidím světla vesnice nebo jinou cestu než přímo přes ni?
Petr: Uhni, čubo! Tasím obouručák, jdu rovnou k ní a řvu jí do ksichtu, a jestli neuhne, tak ji seknu. Jani, měj luk na ty ve smrkách, a Lucko, drž se mi za zadkem.
Lucie: Péťo, meč dolů, prosím tě, kdyby nás chtěla sežrat, už to dávno udělala. Ilse vystoupí pomalu vedle Brannoca, ukáže prázdné ruce, zabručí ke svému bohu „jestli je tohle další tvůj vtip, tak se nesměju“ a prohlíží si vlčici: není zraněná nebo vyhublá, a nedívá se někam, jako by nás chtěla někam zavést?

**DM:**

> Brannoc tasí a s řevem vyrazí proti vlčici. Stíny ve smrcích se zastaví, žádný ale nevyběhne. Vlčice nezavrčí ani neucukne. Teprve když je Brannoc skoro na dosah meče, ustoupí o krok dozadu.
> 
> Sníh pod její zadní tlapou se utrhne. Beze zvuku zmizí dolů a dopad neslyšíte. Vlčice přenese váhu dopředu a zůstane stát na samé hraně. **Cesta za ní nepokračuje, je tam strž**, zakrytá převisem navátého sněhu. Brannoku, stojíš pár stop od okraje a pod botami ti to tiše zapraská.
> 
> **Tilly**, ve smrcích napočítáš tři vlky, asi čtyřicet stop od vás. Kdyby chtěli, jsou u vás během chvilky. Krýt se dá za kmeny na kraji lesa, jenže tam jsou i oni, nebo za balvanem dva skoky za tebou. Světlo nevidíš nikde žádné. Vpravo ale z cesty odbočuje zavátý úvozek dolů do údolí a na té straně žádný vlk není.
> 
> **Ilse**, vlčice není zraněná ani vyhublá, naopak je dobře živená. Hlad ji sem nepřivedl. A díváš se správně: pohlédne na tebe, pak dolů k tomu úvozku a zase na tebe. Když se odtamtud opře vítr, ucítíš slabě kouř.
> 
> Brannoku, meč máš v ruce a vlčici na dosah. Uhnula, ale dál už nemá kam. Jestli tam sekneš, budeš to dělat na sněhu, který nemusí držet.
> 
> **Co uděláte?**

*Jana privately (fun 5):* The hidden ravine was a great reveal that rewards caution, and the wolf seems to be guiding us, which I love, as long as Petr doesn't swing.

*Petr privately (fun 3):* The hidden ravine was a nice trick and I nearly walked into it, but I still haven't hit anything.

*Lucie privately (fun 4):* I'm properly annoyed that Petr charged in shouting, but the wolf turning out to be a guide is lovely and I want to know who she is.

### Round 1.4

Jana: Péťo, nesekej a nedupej, pomalu couvej po vlastních stopách, ta bába ti právě zachránila život. Já vytahuju z batohu lano, hodím mu konec a druhý obtočím kolem nejbližšího pevného kmene nebo toho balvanu; dosáhne to k němu? A pak bych šla tím úvozkem za kouřem, tam vlci nejsou.
Petr: Meč dolů nedám, Lucko, zapomeň. Udělám krok zpátky, ale to není ústup, jen nechci sletět do díry kvůli psovi, a řeknu jí: „S tebou jsem ještě neskončil.“ Jdeme tím úvozkem za kouřem, a kdo nám tam bude dělat problémy, dostane přes držku.
Lucie: Petře, ty jeden pitomče, ona nám právě zachránila krk! Nehejbej se prudce a pomalu couvej po vlastních stopách; Ilse si lehne do sněhu a podá ti násadu palcátu, ať se máš čeho chytit (dosáhnu na něj, aniž bych šla na ten převis?). Jani, z toho úvozku je cítit kouř a ona se tam sama dívala, myslím, že nás tam posílá.

- #11 `search` {"book": "guide", "query": "burglar's pack contents rope", "limit": 5} (Checking whether Tilly's pack really holds a rope and how long it is.)
      - guide:adventuring-gear-burglars-pack-16-gp | Adventuring Gear: Burglar's Pack (16 GP) (rule): A Burglar’s Pack contains the following items: Backpack, Ball Bearings, Bell, 10 Candles, Crowbar, Hooded Lantern, 7 flasks of Oil, 5 days of Rations, Rope, Tinderbox, and Waterskin.
      - guide:adventuring-gear-explorers-pack-10-gp | Adventuring Gear: Explorer's Pack (10 GP) (rule): An Explorer’s Pack contains the following items: Backpack, Bedroll, 2 flasks of Oil, 10 days of Rations, Rope, Tinderbox, 10 Torches, and Waterskin.
      - guide:adventuring-gear-dungeoneers-pack-12-gp | Adventuring Gear: Dungeo …

- #12 `write_page` {"page": "prubeh-hry", "append": "\n\n**Na hřebeni.** Brannoc šel na [[stories:vlci-zima/sedivka]] s mečem a řval, ale nesekl. Vlčice ustoupila a tím odhalila strž pod převisem. Tilly a Ilse pochopily, že je zachránila; Brannoc jí řekl „S tebou jsem ještě neskončil“. Nikdo vlkům neublížil. Hrdinové ho jistí lanem a palcátem a jdou zavátým úvozkem dolů za kouřem k bráně [[stories:vlci-zima/jedlovec]]."} (Recording how the heroes treated the wolves, since it matters later.)
      Changed prubeh-hry.

**DM:**

> Lano v batohu máš, Tilly, a s přehledem dosáhne. Smyčka kolem balvanu drží a druhý konec letí Brannocovi. Ilse leží na pevném sněhu před převisem a násada palcátu vystačí akorát. Hod není potřeba, máte to jištěné pořádně.
> 
> Brannoc couvá, krok, druhý. Při třetím se kus převisu před ním odlomí a zmizí. Lano se napne, Ilse zabere a Brannoc stojí na pevné zemi, i s mečem.
> 
> Vlčice tou dobou už stojí stranou u smrků. Brannocovu hrozbu vyslechne, chvíli si ho měří a pak odejde mezi stromy.
> 
> Úvozkem klesáte v závějích po kolena. Vlci jdou nahoře po obou stranách, pořád stejně daleko. Zastaví se až u kruhu zasněžených kamenů, za kterým se ze tmy vynoří dřevěná hradba a zavřená brána. Za ní je cítit kouř a čerstvý chleba. Nikde ani světýlko. Nad bránou se ve větru houpe prázdný železný hák.
> 
> Tilly, zblízka si všimneš, že dřevo brány je zvenku podrápané a ve škrábancích zaschla krev. Jsou ve výšce lidských rukou, ne tlap.
> 
> Za bránou zavrže sníh. Někdo tam stojí a šeptá:
> 
> „Slyšels? Někdo tam je.“
> 
> „Neotvírej,“ odpoví mužský hlas. „To je jen vítr.“
> 
> Mráz přituhuje a tma je skoro úplná. **Co uděláte?**

*Jana privately (fun 5):* The bloody hand-height scratches and frightened villagers are a great hook, and I'm properly tense about what's out here with us.

*Petr privately (fun 4):* A locked gate and a coward behind it is exactly my kind of target, though I'm still waiting for an actual fight.

*Lucie privately (fun 5):* The bloody handprints and the people refusing to open are deliciously creepy, and this is the moral knot I hoped for, as long as Petr keeps quiet.

### Round 1.5

Jana: Lidi, ty škrábance nejsou od vlků, to dělaly ruce, takže Péťo, žádný bušení mečem. Zavolám potichu: „Nejsme vítr, jsme tři živí pocestní a mrzneme, klidně si nás nejdřív prohlídněte.“ A mezitím se koukám za sebe a po hradbě: jak je vysoká, dá se přelézt, a nehýbe se venku za těmi kameny ještě něco kromě vlků?
Petr: Zabuším jílcem na bránu, až se to otřese: „Vítr ti dá přes držku! Otevírej, dědku, nebo ti tu bránu rozštípu na třísky a zatopím si s ní!“ No co, Lucko, ty kecy o pitomci sis už vybrala, tak teď kecám já.
Lucie: Péťo, teď fakt schovej ten meč a mlč, ať nás pustí dovnitř. Ilse jemně zaklepe a řekne: „Nejsme vítr, dobrý lidi, jsem sestra Ilse, léčitelka, jsme tři a mrzneme; jestli máte někoho nemocnýho nebo zraněnýho, podívám se na něj.“ A potichu k Jance: ty škrábance jsou od rukou, takže tady už někoho venku nechali, co?

- #13 `write_page` {"page": "prubeh-hry", "append": "\n\n**U brány.** Hrdinové viděli prázdný hák a krvavé škrábance od lidských rukou; Ilse a Tilly tuší, že tu někoho nechali venku. Brannoc bušil jílcem a vyhrožoval, Ilse nabídla léčení. Otevřela [[stories:vlci-zima/apolena]] vlastním klíčem, proti vůli [[stories:vlci-zima/kalina]]. Kalina sám od sebe řekl, že tu noc foukal vítr, a zve je do krčmy. Vlci zůstali sedět za kameny a dívají se na hák. Hradba asi 12 stop, závěje zvenku sahají do dvou třetin. Apolena ještě nedala lektvary."} (Recording who opened the gate and what the heroes have noticed.)
      Changed prubeh-hry.

**DM:**

> Rána jílcem se rozlehne celou vesnicí a za branou je najednou mrtvé ticho. Nikdo nenadává ani nevolá stráž. Jen tam někdo přestal dýchat.
> 
> Pak zazní Tillyin tichý hlas a Ilsino jemné zaklepání.
> 
> „Vítr se nepředstavuje, Matouši,“ řekne stará žena.
> 
> „Apoleno, dej sem ten klíč.“
> 
> „Jednou jsem tě poslechla.“
> 
> **Tilly**, hradba má asi dvanáct stop, ale závěje sahají do dvou třetin, takže by se přelézt dala. Venku se kromě vlků nehýbe nic. Sedí v řadě za kameny a nedívají se na vás, ale nahoru na prázdný hák.
> 
> Zarachotí zámek a brána se pootevře. Stojí v ní drobná stařena v mužském kožichu se svíčkou v dlani. „Honem dovnitř, děti.“
> 
> Za ní je široký chlap s rukama od mouky. Přejede vás očima a pohne rty, jako by vás počítal. Pak si všimne Brannocova meče a ztěžka polkne.
> 
> „Matouš Kalina, rychtář. Odpusťte, v téhle vánici člověk slyší ledacos. Před devíti dny to bylo stejné. Tu noc foukal vítr, nic než vítr.“ Nikdo se ho na to neptal. „Pojďte do krčmy, je tam teplo a chleba. A jestli s tím mečem umíte, měl bych pro vás práci. Čtyřicet zlatých, když ti vlci zmizí.“
> 
> Stařena na něj nepohlédne. Dívá se na Ilse a prstem tiše ťuká do svícnu, pořád dokola.
> 
> Brána se za vámi zavře. **Co uděláte?** Jdete s rychtářem do krčmy, zdržíte se u stařeny, nebo se rozdělíte?

*Jana privately (fun 5):* The guilty mayor blurting out 'nine days ago' is delicious; someone was clearly locked outside, and I'm hooked on finding out who.

*Petr privately (fun 5):* A shifty mayor is the best thing that's happened all evening, someone important who is obviously lying and within grabbing distance.

*Lucie privately (fun 5):* Now this is the good stuff: a guilty mayor, a brave old woman and someone left outside, and I really don't want Petr to turn it into a wolf cull for money.

### Round 1.6

Jana: Nerozdělujeme se. Pane rychtáři, rádi se ohřejeme, ale paní Apolena půjde s námi, a o těch čtyřiceti se budeme bavit, až nám řeknete, co bylo před devíti dny a komu patří ty krvavé škrábance na bráně. (A potichu k Lucce: koukej, jak ťuká, zeptej se jí, kolikrát a proč.)
Petr: Hele, rychtáři, na devět dní starej vítr se tě nikdo neptal, tak koho jste tu tenkrát nechali mrznout za bránou? Chytím ho za kožich, ať se mi kouká do očí: a čtyřicet zlatejch je almužna, chci osmdesát a pravdu, jinak si ty vlky pustím přímo do krčmy.
Lucie: Žádný rozdělování, a Péťo, na ty čtyřicet zlatých zatím nekývej, dokud nevíme, kdo má vlastně pravdu. Ilse vezme stařenu pod paží, „babičko, vy jste úplně prokřehlá, máte doma něco teplýho? Rádi bysme šli k vám,“ a potichu se zeptá: „Koho jste před devíti dny neotevřeli?“

- #14 `roll` {"dice": "1d20+2", "target": 13, "reason": "Brannoc zastrašuje rychtáře Kalinu: úspěch = slíbí 80 zlatých, neúspěch = zůstane u 40 a přiběhnou vyděšení vesničané"} (Kalina could give in or dig in, and both outcomes change the scene.)
      1d20+2 = 17 (dice: 15). Success against 13.

- #15 `write_page` {"page": "prubeh-hry", "append": "\n\n**Přiznání u brány.** Brannoc chytil Kalinu za kožich (zastrašování 17, úspěch): odměna je teď 80 zlatých, když vlci zmizí. Hrdinové ji zatím nepřijali. Apolena řekla o 37 ranách na bránu, o klíči v kapse, o zhaslé lucerně a vlčím smíru. Kalina přiznal, že zakázal otevřít vozkům z Dolní Lhoty (dvoje sáně) a že před dvěma lety pohřbil šest dětí. O obilí mlčel. Řekl, že podle vlkaře Rouse byli ráno všichni mrtví a že sáně leží v úvozu, hodinu cesty. Rous spí v krčmě a zítra v poledne jde na vlky. Hrdinové ještě nevědí o obilí, Justýně ani Rousově krádeži. Lucerna je zamčená v rychtě, hrdinové vědí, že ji má Kalina."} (Recording what has been admitted and what is still hidden.)
      Changed prubeh-hry.

- #16 `write_page` {"page": "sestra-ilse", "append": "\n\nOd Apoleny dostala 2 léčivé lektvary ([[guide:adventuring-gear-potion-of-healing-50-gp]], každý 2d4 + 2 životů, bonusová akce)."} (Apolena gives Ilse two healing potions.)
      Changed sestra-ilse.

**DM:**

> Brannoc přitáhne Kalinu za kožich, až mu z rukou opadá mouka. Rychtář se nebrání.
> 
> „Osmdesát,“ vydechne. „Dobře, osmdesát. Jen tu proboha nekřičte.“
> 
> „Sedmatřicet,“ řekne Apolena. Prst na svícnu se zastaví. Dívá se na Ilse. „Tolikrát zaklepali, holka. Pak přestali. Stála jsem tady a klíč jsem měla v kapse.“
> 
> Ukáže nahoru na prázdný hák. „Čtyřicet let jsem tam věšela světlo. Dokud svítí a pocestným se otvírá, vlci zůstanou za kameny. Takový je smír. Tu noc ho dal Matouš zhasnout a zamkl ho u sebe v rychtě.“
> 
> Kalina zavře oči. Když promluví, je to skoro šepot.
> 
> „Vozkové z Dolní Lhoty. Dvoje sáně. Zakázal jsem otevřít, já, nikdo jiný. Předloni jsme otevřeli každému a v březnu jsem pohřbil šest dětí.“ Polkne. „Ráno tam došel vlkař Rous. Prý byli všichni mrtví. Leží v úvozu, hodinu odsud. Rous spí v krčmě a zítra v poledne jde na ty vlky.“
> 
> **Tilly**, ty jsi zvyklá všímat si, co lidé zamlčují. O tom, co ty sáně vezly, neřekl ani slovo.
> 
> Apolena vtiskne Ilse do dlaně dvě lahvičky. „Léčivé. Od těch, co je už nepotřebují.“ Každá vrátí 2k4+2 životů a vypije se bonusovou akcí.
> 
> Za okny chalup se pohnou stíny, ale ven nikdo nevyjde. Schůdky vedle brány vedou k Apoleně do světničky, naproti přes náves je krčma a za ní tmavá sýpka.
> 
> **Kam půjdete a co uděláte?** A Brannoku, pustíš ho?

*Jana privately (fun 5):* This is great: a real moral dilemma with a clear tactical lever (relight the hook), and the unmentioned cargo smells like the next twist.

*Petr privately (fun 4):* Now it's getting good: a guilty mayor on his backside and a wolf hunter who smells like a liar and a proper brawl.

*Lucie privately (fun 5):* I love that nobody here is simply the villain; relighting the lantern before noon feels like the way to beat this without a slaughter, if Petr lets go.

### Round 1.7

Jana: Pusť ho, Péťo. Rychtáři, nám to nevychází: vlky nemusí nikdo zabíjet, stačí zase rozsvítit, takže lucernu z rychty sem, a hned. A co ty sáně vezly a kde to teď je, protože jestli to má Rous nebo vy, chci to vědět dřív, než půjdeme spát.
Petr: Pustím ho, ale tak, až sedne prdelí do sněhu: „Šest dětí mě mrzí, ale sedmatřicetkrát ti klepali, ty srabe.“ A jdu rovnou do krčmy vykopnout z postele toho Rouse, chci vědět, co fakt našel v těch saních, kdo se mnou?
Lucie: Pusť ho, Péťo, je to chlap, co pohřbil šest dětí a pak udělal strašnou věc, rozbitím nosu nic nespravíš. Ilse schová lahvičky a zeptá se: „Apoleno, když to světlo dneska znova pověsíme, bude smír zase platit? A Matouši, dejte nám tu lucernu, hned, ať to zkusíte napravit sám.“

- #17 `write_page` {"page": "prubeh-hry", "append": "\n\n**V krčmě.** Kalina přiznal obilí: 24 pytlů se značkou klasu v kruhu z Lhoty, leží v sýpce, Lhota za ně dala poslední peníze. Sám odemkl truhlu a drží v ruce nezapálenou [[stories:vlci-zima/lucerna]]. Apolena řekla, že světlo je jen půlka smíru: brána se musí otvírat a mrtví patří do země. Brannoc vykopl z postele [[stories:vlci-zima/rous]]; jsou s ním 2 pacholci a pes. Rous se prořekl: „Ten s tou nohou se pořád ptal po dceři,“ ačkoli tvrdí, že byli všichni mrtví. Drží si kožich přes pás, má tam Tobiášův měšec (hrdinové ho neviděli). Přezdívky: Brannoc Beran, Tilly Drobek, Ilse Svatá."} (Recording the grain, the lantern and Rous's slip.)
      Changed prubeh-hry.

**DM:**

> Brannoc pustí a rychtář si sedne do sněhu. Na toho srabe neřekne nic. K Tilly ale zvedne hlavu.
> 
> „Obilí. Dvacet čtyři pytlů, na každém klas v kruhu. Je u mě v sýpce. Lhota za ně dala poslední peníze.“ Rozhlédne se po tmavých oknech. „A my z něj pečeme.“
> 
> „Když světlo pověsíme, bude to půlka smíru,“ odpoví Apolena Ilse. „Brána se musí otvírat. A mrtví patří do země, ne pod sníh.“
> 
> Kalina vstane a jde do krčmy první. Krčma i rychta jsou pod jednou střechou, takže zůstáváte pohromadě. Pod schody odemkne truhlu a vytáhne těžkou tepanou lucernu s matnými skly. Drží ji oběma rukama a nehýbe se.
> 
> O kus dál Brannoc rozkopne dveře světnice a hned nato i postel. Vyskočí z ní hubený chlap a směje se, ještě než dopadne na nohy. Voní jalovcem. Ze sousedních postelí se zvedají dva rozložití pacholci a zpod stolu zavrčí velký pes.
> 
> „No nazdar, Berane! Takhle mě nebudila ani nebožka máma.“ Koukne ke dveřím. „A Drobek se Svatou k tomu. Hynek Rous, vlkař.“
> 
> Na otázku po saních pokrčí rameny. „Co bych našel? Prázdné sáně a čtyři zmrzlé chudáky. Všichni tuzí jak prkna, když jsem přišel. Smutné. Ten s tou nohou se pořád ptal po dceři.“
> 
> Je ticho. Pacholci se na sebe podívají. Rous se usmívá dál, jen si rukou přitáhne kožich přes opasek.
> 
> Meče mají opřené u zdi, Rousův luk visí nad postelí. Brannoc stojí mezi nimi a dveřmi, Tilly a Ilse hned za ním. Kalina to z chodby slyšel taky a lucerna se mu v rukou třese.
> 
> **Co uděláte?**

*Jana privately (fun 5):* Catching Rous in his own lie is the best moment so far, and I'm worried about that daughter and ready for a fight if he reaches for anything.

*Petr privately (fun 5):* He just hung himself with his own mouth, so I finally get a fully justified punch-up.

*Lucie privately (fun 5):* Catching Rous in his own words is the best moment of the night, and now I'm dreading that Petr will settle it with steel before we learn about the daughter.

### Round 1.8

Jana: Moment, to nesedí: všichni byli tuzí jak prkna, ale jeden se pořád ptal po dceři? Takže žili, Rousi, takže co máš pod tím kožichem a kde je ta holka? Péťo, drž dveře, já si stoupnu mezi něj a ten luk, ruku na meči, a zatím nikdo neseká.
Petr: Moment, mrtvej se tě ptal po dceři? Ty hajzle! Dávám mu hlavičku do ksichtu, než se dostane k meči, a druhou rukou mu rvu ten kožich od pasu; Jani, Lucko, pohlídejte ty dva a psa!
Lucie: Počkej, počkej: jak se tě mohl mrtvej ptát po dceři, Hynku? Péťo, ani hnout, chci to slyšet od něj; Ilse se mu podívá do očí: „Žil, když jsi k němu přišel, a co to schováváš u pasu?“ A pane DM, vidím tam pod kožichem něco?

- #18 `read_page` {"page": "guide:craft/running-fights"} (Brannoc's headbutt may start the first fight.)
      # Running Fights (craft)
      Page: guide:craft/running-fights
      Summary: How to set up, run and end a fight so that it stays fast, fair and tied to the story.
      
      ## Before
      
      Ask what each side wants. Few creatures fight to the death: beasts flee when hurt, bandits surrender, guards call for
      help. A fight with a goal besides killing (hold the door, grab the child, stop the ritual) is nearly always better.
      
      Give each creature its own page, copied from the guide, so that each keeps its own hit points. Draw a map when
      position matters: more than a couple of enemies, ranged attacks, or a place with somethin …

- #19 `search` {"book": "guide", "query": "unarmed strike damage grapple shove", "limit": 5} (Finding the rule for a headbutt.)
      - guide:unarmed-strike | Unarmed Strike (rule): Instead of using a weapon to make a melee attack, you can use a punch, kick, headbutt, or similar forceful blow.
      - guide:grappling | Grappling (rule): A creature can grapple another creature. Characters typically grapple by using an Unarmed Strike. Many monsters have special attacks that allow them to quickly grapple prey.
      - guide:grappler | Grappler (feat): General Feat (Prerequisite: Level 4+, Strength or Dexterity 13+) You gain the following benefits. Ability Score Increase. Increase your Strength or Dexterity score by 1, to a maximum of 20. P …

- #20 `copy_page` {"from": "stories:vlci-zima/rous"} (Rous needs his own hit points now.)
      Copied stories:vlci-zima/rous to hynek-rous.
      
      Hubený, veselý, voní jalovcem. Každému hned vymyslí přezdívku a pak ho nenazve jinak.
      
      **Chce** kožešiny, Kalinovy peníze a hlavně ticho. Kdyby se to provalilo, čeká ho provaz.
      
      **Ví**, kde jsou sáně i mrtví, sám je přikryl chvojím. Ví, že s vlky chodí někdo v malých botách. U pasu nosí Tobiášův
      měšec se značkou klasu a v něm 60 zlatých.
      
      **Prozradí se**, když o mrtvých mluví moc přesně: „Ten s tou nohou se pořád ptal po dceři.“ Vhled SO 14, nebo bez hodu
      pro toho, kdo viděl těla.
      
      Na hrdiny je milý a chce je mít na lovu, dokud se neptají. Zahnaný  …

- #21 `copy_page` {"from": "guide:tough", "title": "Pacholek", "count": 2} (Rous's two men are in the room.)
      Copied guide:tough to pacholek-1, pacholek-2.
      
      ### Traits
      **Pack Tactics.** The tough has Advantage on an attack roll against a creature if at least one of the tough’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.
      
      ### Actions
      **Mace.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Bludgeoning damage.
      **Heavy Crossbow.** Ranged Attack Roll: +3, range 100/400 ft. Hit: 6 (1d10 + 1) Piercing damage.
      
      Stats: {"abilities":{"cha":{"mod":0,"save":0,"score":11},"con":{"mod":2,"save":2,"score":14},"dex":{"mod":1,"save":1,"score":12},"int":{"mod":0, …

- #22 `copy_page` {"from": "guide:mastiff", "title": "Rousův pes"} (Rous's dog is in the room.)
      Copied guide:mastiff to rousuv-pes.
      
      ### Actions
      **Bite.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Piercing damage. If the target is a Medium or smaller creature, it has the Prone condition.
      
      Stats: {"abilities":{"cha":{"mod":-2,"save":-2,"score":7},"con":{"mod":1,"save":1,"score":12},"dex":{"mod":2,"save":2,"score":14},"int":{"mod":-4,"save":-4,"score":3},"str":{"mod":1,"save":1,"score":13},"wis":{"mod":1,"save":3,"score":12}},"ac":12,"attacks":[{"bonus":3,"damage":[{"dice":"1d6+1","type":"piercing"}],"kind":"melee","name":"Bite","reach":5}],"cr":0.125,"hp":5,"hp_dice":"1d8+1","in …

- #23 `roll` {"dice": "1d20+3", "reason": "Iniciativa: Tilly"} (Brannoc is starting a fight, so turn order matters.)
      1d20+3 = 12 (dice: 9).

- #24 `roll` {"dice": "1d20+1", "reason": "Iniciativa: Brannoc"} (Brannoc is starting a fight, so turn order matters.)
      1d20+1 = 18 (dice: 17).

- #25 `roll` {"dice": "1d20", "reason": "Iniciativa: Ilse"} (Brannoc is starting a fight, so turn order matters.)
      1d20 = 20 (dice: 20). Natural 20!.

- #26 `roll` {"dice": "1d20+2", "reason": "Iniciativa: Rous"} (Brannoc is starting a fight, so turn order matters.)
      1d20+2 = 16 (dice: 14).

- #27 `roll` {"dice": "1d20+1", "reason": "Iniciativa: oba pacholci"} (Brannoc is starting a fight, so turn order matters.)
      1d20+1 = 10 (dice: 9).

- #28 `roll` {"dice": "1d20+2", "reason": "Iniciativa: pes"} (Brannoc is starting a fight, so turn order matters.)
      1d20+2 = 18 (dice: 16).

- #29 `roll` {"dice": "1d20+5", "target": 13, "reason": "Brannoc dává Rousovi hlavičku a rve mu kožich: zásah = 4 zranění a kožich povolí, vedle = Rous se vykroutí"} (Petr declared the headbutt and it is Brannoc's turn.)
      1d20+5 = 17 (dice: 12). Success against 13.

- #30 `update_stats` {"page": "hynek-rous", "add": {"hp": -4}} (The headbutt did 4 damage.)
      Hynek Rous: hp: 27 -> 23

- #31 `roll` {"dice": "1d20+3", "target": 16, "reason": "Rousův pes kouše Brannoca"} (The dog acts right after Brannoc and defends its master.)
      1d20+3 = 19 (dice: 16). Success against 16.

- #32 `roll` {"dice": "1d6+1", "reason": "Zranění od psího kousnutí, Brannoc"} (The dog's bite hit Brannoc.)
      1d6+1 = 2 (dice: 1).

*DM between calls:* Chviličku, dohrávám první kolo rvačky: hlavička sedla a pes se zakousl do Brannoca.

- #33 `update_stats` {"page": "brannoc", "add": {"hp": -2}, "set": {"conditions": ["prone"]}} (The dog's bite did 2 damage and knocked Brannoc prone.)
      Brannoc: conditions: [] -> ["prone"]; hp: 20 -> 18

- #34 `write_page` {"page": "prubeh-hry", "append": "\n\n**Rvačka v krčmě, 1. kolo.** Pořadí: Ilse 20, Brannoc 18, pes 18, Rous 16, Tilly 12, pacholci 10. Brannoc dal [[hynek-rous]] hlavičku a rozerval mu kožich, všichni viděli měšec s klasem v kruhu. [[rousuv-pes]] Brannoca kousl a povalil. Rous popadl krátký meč, couvl k oknu a slíbil [[pacholek-1]] a [[pacholek-2]] půlku měšce. Tvrdí, že měšec našel. Pacholci váhají, dají se přesvědčit. Tilly stojí mezi Rousem a lukem a je na tahu."} (Recording the fight's order and state.)
      Changed prubeh-hry.

**DM:**

> Ilse se vlkaři podívá do očí a úsměv v nich není. Pod kožichem se mu u pasu rýsuje něco těžkého, velkého jako pěst. „Žil, nežil,“ začne Rous, „Svatá, v takovém mrazu...“
> 
> Větu nedořekne. **Brannoc** mu dá hlavičku, až to křupne, a rozerve mu kožich. Na opasku visí nacpaný měšec a na něm je vyšitý klas v kruhu.
> 
> **Pes** vystřelí zpod stolu, zakousne se Brannocovi do lýtka a strhne ho na zem. Brannoku, máš 18 životů z 20 a ležíš. Vstát tě bude stát polovinu pohybu.
> 
> **Rous** s krví pod nosem popadne od zdi krátký meč a couvne k oknu. Na luk nedosáhne, stojí u něj Tilly.
> 
> „Našel jsem ho ve sněhu!“ vyhrkne. „Chlapi, na ně! Půlka měšce je vaše!“
> 
> Pacholci sáhnou po palicích, ale nevykročí. Starší zírá na ten klas. „Hynku, tys říkal, že u sebe nic neměli.“
> 
> Kalina ve dveřích zašeptá: „To je lhotecká značka.“
> 
> Teď je na tahu **Tilly**, hned po ní pacholci a pak znovu Ilse a Brannoc. Rous je od tebe asi deset stop, zády k oknu s okenicí. Pes stojí nad Brannocem, takže na oba máš spojence blízko jen u psa: na něj by ti Sneak Attack platil, na Rouse zatím ne. Pacholci váhají a pár správných slov by s nimi mohlo pohnout.
> 
> **Tilly, co uděláš?** Ilse a Brannoku, rozmyslete si zatím svůj tah.

*Jana privately (fun 5):* A tense, well-set-up fight where words can still split the enemy, and the Sneak Attack rule was applied correctly.

*Petr privately (fun 5):* Blood, a dog on my leg and a proven villain with a sword: this is what I came for.

*Lucie privately (fun 3):* I'm irritated that Petr's headbutt turned a confession into a brawl, though the purse and the wavering henchmen mean it can still be talked down.

### Round 1.9

Jana: Seknu krátkým mečem po psovi, Brannoc je hned u něj, takže Sneak Attack, a jestli to jde, meč mám plochou stranou, ať ho jenom omráčíme. A zařvu na pacholky: „Slyšeli jste, lhal vám! Ty sáně měly peníze a on je nechal umřít, chcete za něj viset?“
Petr: Au, ten čokl mi žere nohu! Jani, sejmi toho psa a pacholkům řekni, ať se na tu krysu vykašlou, já ve svým tahu vstanu, na psa se vyseru a jdu rovnou po Rousovi obouručákem.
Lucie: Péťo, no to snad ne, on už skoro mluvil! Jani, hraj, a já si na svůj tah chystám řeč na ty dva kluky: že je Hynek obelhal, že to obilí jedí z mrtvých, a kdo položí palici, může nám pomoct je pochovat; a ptát se budu po tý holce, takže ho prosím nezabíjejte.

- #35 `roll` {"dice": "1d20+5", "target": 12, "reason": "Tilly útočí krátkým mečem naplocho na psa: zásah ho omráčí"} (Jana attacks the dog on her turn.)
      1d20+5 = 19 (dice: 14). Success against 12.

- #36 `roll` {"dice": "1d20", "advantage": "advantage", "target": 13, "reason": "Tilly přesvědčuje pacholky, výhoda za měšec: úspěch = starší položí palici a mladší neútočí, neúspěch = mladší zaútočí na Tilly"} (Her words could turn the wavering men before they act.)
      1d20 = 11 (dice: 7, 11), with advantage, dropping 7. Failure against 13.

- #37 `roll` {"dice": "1d20+4", "target": 14, "reason": "Mladší pacholek útočí palicí na Tilly"} (The persuasion failed, so the younger man attacks Tilly.)
      1d20+4 = 9 (dice: 5). Failure against 14.

- #38 `update_stats` {"page": "rousuv-pes", "set": {"hp": 0, "conditions": ["unconscious"]}} (Tilly's hit does at least 5 damage with Sneak Attack, enough to knock the dog out.)
      Rousův pes: conditions: null -> ["unconscious"]; hp: 5 -> 0

- #39 `roll` {"dice": "1d20+3", "advantage": "advantage", "target": 13, "reason": "Ilse domlouvá pacholkům, výhoda za měšec: úspěch = oba nechají boje, neúspěch = mladší bojuje dál"} (Lucie prepared this speech for her turn, which is next.)
      1d20+3 = 20 (dice: 17, 17), with advantage, dropping 17. Success against 13.

- #40 `roll` {"dice": "1d20+5", "target": 13, "reason": "Brannoc vstane a útočí obouručním mečem na Rouse"} (Petr declared this for his turn, right after Ilse's.)
      1d20+5 = 19 (dice: 14). Success against 13.

- #41 `roll` {"dice": "2d6", "reason": "Brannocův obouručák, první hod na zranění (1 a 2 platí za 3, pak +3)"} (Brannoc hit Rous and Savage Attacker rolls the dice twice.)
      2d6 = 6 (dice: 5, 1).

- #42 `roll` {"dice": "2d6", "reason": "Brannocův obouručák, druhý hod díky Savage Attacker (1 a 2 platí za 3, pak +3)"} (Brannoc hit Rous and Savage Attacker rolls the dice twice.)
      2d6 = 8 (dice: 5, 3).

- #43 `update_stats` {"page": "hynek-rous", "add": {"hp": -11}} (Brannoc's greatsword did 11 damage.)
      Hynek Rous: hp: 23 -> 12

- #44 `update_stats` {"page": "brannoc", "set": {"conditions": []}} (Brannoc stood up on his turn.)
      Brannoc: conditions: ["prone"] -> []

- #45 `write_page` {"page": "prubeh-hry", "append": "\n\n**Konec rvačky.** Tilly omráčila psa (žije). Ilse přesvědčila oba pacholky, položili palice a chtějí pomoct pohřbít mrtvé. Brannoc Rouse zranil a Rous se vzdal (12 životů z 27), odhodil meč. Přiznal, že vozka ráno žil a že mu vzal měšec (60 zlatých, leží na zemi, nikdo ho zatím nevzal). O dívce řekl, že malé stopy mezi vlčími vedou od úvozu ke staré uhlířské chatě ([[stories:vlci-zima/chata]]), a tvrdí, že je posedlá. Kalina nabídl Lhotě půlku obilí a drží nezapálenou lucernu. Je první noc, vlci sedí za kameny. Otevřené: co s Rousem, lucerna, dívka, mrtví, obilí."} (Recording how the fight ended and what is open.)
      Changed prubeh-hry.

**DM:**

> Rvačka je dohraná, tady je, jak dopadla.
> 
> **Tilly** praští psa plochou čepele za ucho. Svalí se a zůstane ležet, dýchá. Její křik ale mladšího pacholka spíš vyděsí. Ožene se po ní palicí a rozštípne rám postele.
> 
> Pak promluví **Ilse** o chlebu upečeném z obilí mrtvých a o těch, kdo ještě leží pod sněhem. Starší položí palici na zem. Mladší se podívá na svou, jako by nevěděl, kde ji vzal, a pustí ji taky. „My šli na kožešiny,“ hlesne. „Pomůžeme vám je pohřbít.“
> 
> **Brannoc** vstane, dvěma kroky je u okna a obouručák Rouse rozsekne od ramene po žebra. Rous narazí do okenice, meč mu vypadne a zvedne ruce.
> 
> „Dost! Vzdávám se!“ Měšec se utrhl a leží mezi vámi na podlaze. „Dobře, ráno ještě žil. Stejně by to nepřežil. Je tam šedesát zlatých, půlka je vaše a nikdy jste mě neviděli.“
> 
> „A ta holka?“ zeptá se Kalina ode dveří. Je bílý jako jeho mouka.
> 
> „Malé stopy mezi vlčími,“ procedí Rous. „Vedou od úvozu ke staré uhlířské chatě. Je posedlá, chodí s nimi!“
> 
> „Žije,“ vydechne Apolena.
> 
> Kalina se podívá na lucernu ve svých rukou. „Půlku obilí Lhotě vrátím. Hned zítra.“ Hlas se mu zlomí. „Ale nevím, jestli mám právo tohle rozsvítit.“
> 
> Venku dlouze zavyje vlk a ostatní se nepřidají. Je noc, dívka je někde v lese a Rous krvácí na podlahu.
> 
> **Co uděláte s Rousem, s měšcem a s lucernou? A vyrazíte za dívkou hned, nebo až ráno?**

*Jana privately (fun 5):* A satisfying fight that ended in surrender, and now a rescue with a real time pressure and a redemption moment for the mayor; I'm very invested.

*Petr privately (fun 5):* That was a great fight and I got my big hit in, and now there's a clear reason to charge straight back into the night.

*Lucie privately (fun 4):* The ending of this fight still felt like Petr's sword getting its way, but a lost girl among wolves and a mayor who has to relight his own lantern have me hooked again.

### Round 1.10

Jana: Rouse svážu svým lanem a zamkneme ho, měšec jde celý Lhotě, a Matouši, tu lucernu pověsíte vy, hned, právě proto, že na to nemáte právo, ale dlužíte to. Za holkou bych šla hned, v tomhle mrazu do rána nemusí vydržet: jak je ta chata daleko a zná k ní někdo cestu? Lucko, koukni ještě Péťovi na tu nohu, než vyrazíme.
Petr: Rousovi dám ještě jednu jílcem do zubů, svážeme ho Janiným lanem a měšec jde Lhotě, né jemu; a ty, Kalino, neskuhrej a pověs tu zasranou lampu. Pro holku jdem hned, nenechám děcko mrznout, a jestli má někdo ze smečky problém, tím líp.
Lucie: Rouse svážeme a ošetřím ho jen tak, aby neumřel, protože ho bude soudit Lhota, ne Péťův meč, a těch šedesát zlatých patří jim, ne nám. Matouši, o právo nejde, je to vaše povinnost, takže tu lucernu hned pověste a otevřete bránu; a my jdem za tou holkou teď, v takovým mrazu do rána nevydrží, jen se ještě podívám Péťovi na tu nohu, i když si to nezaslouží.

- #46 `view_map` {"map": "stories:vlci-zima/chata"} (The heroes are heading to the hut and position will matter there.)
          ABCDEFGHIJKLMNOPQRSTUV
        1 TTTTTTTTTTTTTTTTTTTTTT
        2 T,,,T,,,,,,,,,T,,,,,,T
        3 T,,,,,,#######,,,T,,,T
        4 T,T,,,,#o...o#,,,,,,,T
        5 T,,,,,,#.....+...,,,,T
        6 T,,,T,,#.oo..#,..,,T,T
        7 T,,,,,,###/###,,..,,,T
        8 T,,,,,,,,,,,ooo,..,,,T
        9 T,,,,,,,,,T,,,,,,..,,T
       10 T,,ooo,,,,,,,,,,,,.,,T
       11 T,Tooo,,T,,,,,,,,,..,T
       12 T,,,,,,,,,,~~~~,T,,..T
       13 TTTTTTTTTTTTTTTTTTTT.T
      
      Labels:
      N5: dveře
      K7: díra ve zdi, zavěšená houní
      I4: louče a křesadlo
      J6: pelech, Justýna a vlci
      N8: hranice klád nad pěšinou
      E10: starý milíř
      M12: zamrzlá tůňka pod sněhem
      U13: pěšina k Jedlovci, tudy přijde Rous
      
      Terra …

- #47 `read_page` {"page": "guide:craft/difficulty"} (Sizing the danger at the hut now that Rous is already caught.)
      # Choosing Difficulty (craft)
      Page: guide:craft/difficulty
      Summary: Difficulty classes for rolls, how dangerous a fight will be, and how to adjust one that goes wrong.
      
      ## Rolls
      
      | Difficulty | DC |
      |---|---|
      | Easy | 10 |
      | Medium | 15 |
      | Hard | 20 |
      
      Use 12 or 13 for something a trained person usually manages. If no one would struggle, do not roll. Repeating a failed
      attempt without changing anything does not earn a new roll.
      
      ## Fights
      
      At level 1 a character has about 10 hit points and one bad turn can drop them. Every monster's page has its XP. Add
      them up and compare with this budget fo …

- #48 `write_page` {"page": "prubeh-hry", "append": "\n\n**Světlo a odchod.** Rous je svázaný Tillyiným lanem, ošetřený a zamčený ve sklepě krčmy, hlídají ho kovářka Dorota a starší pacholek; soudit ho má Lhota. Měšec (60 zlatých) nesou hrdinové Lhotě. Kalina před celou vesnicí přiznal, že neotevřel, pověsil a zapálil [[stories:vlci-zima/lucerna]]; brána je otevřená, Apolena u ní zůstala. Brannoc má nohu ovázanou, 18 životů.\n\n**Nová hrozba (upraveno proti příběhu).** Rous už za setmění poslal k chatě parťáka Vávru (zvěd), 2 pacholky a psa. Vávra má dívku umlčet, pacholci vědí jen o kožešinách. Boj proto proběhne na [[stories:vlci-zima/chata]] bez Rouse.\n\n**Cesta.** Šedivka vedla hrdiny přes úvoz (viděli sáně a chvojí se čtyřmi mrtvými, zatím nepohřbené) zkratkou k chatě. Stojí na okraji mýtiny vlevo dole, vidí louče na pěšině zdola, mají asi pět minut. V chatě je [[stories:vlci-zima/justyna]] a vlci."} (Recording the lantern, the prisoner and the new threat at the hut.)
      Changed prubeh-hry.

**DM:**

> Brannoc přidá jílcem a Rous plivne na podlahu zub. Ilse mu ovine rameno tak, aby se dožil soudu, a Tilly ho sváže. Přijde tím o lano, ale uzly drží. Skončí ve sklepě pod zámkem a pod dohledem pacholka a kovářky Doroty. Brannocovu lýtku stačí obvaz.
> 
> Kalina vyleze k háku. Po ránách a křiku je venku celá vesnice. Malý kluk zatahá Apolenu za rukáv: „A ti venku už neklepou?“
> 
> „Neklepou, Ondro,“ řekne Kalina shora, aby to slyšeli všichni. „Protože jsem jim neotevřel.“ A škrtne.
> 
> Světlo prorazí vánici jako nůž. Vlci za kameny vstanou. Smečka se rozestoupí a **šedá vlčice** s natrženým uchem čeká, až vyjdete otevřenou branou.
> 
> Rous se ze sklepa ještě zasměje: „Běžte si! Vávra s chlapama tam vyrazil už za setmění. Kožešiny nepočkají. A svědci taky ne.“
> 
> Vlčice vás vede. Asi po hodině míjíte v úvozu dvoje prázdné sáně a hromadu chvojí, zpod které trčí bota. Vlčice u ní na okamžik skloní hlavu a jde dál, zkratkou do svahu, ještě půl hodiny.
> 
> Pak stojíte na okraji mýtiny:
> 
> - **Chata** je asi šedesát stop před vámi. Ze střechy stoupá tenký kouř, dveře má na opačné straně. V zadní stěně, k vám blíž, visí přes díru houně.
> - **Hranice klád** leží napravo od chaty nad pěšinou a drží ji jediný klín.
> - **Zdola po pěšině** stoupají dvě louče. Slyšíte tři mužské hlasy a psa. Budou tu asi za pět minut.
> 
> Vlčice se posadí vedle Brannoca a podívá se na něj. Nevrčí.
> 
> **Máte pět minut. Jak je využijete a kde bude kdo stát?**

*Jana privately (fun 5):* A great tactical set piece with a clear timer, terrain to use and a chance to end it without killing anyone.

*Petr privately (fun 5):* A log trap, a wolf as backup and three bad guys walking straight at me is about as good as an evening gets.

*Lucie privately (fun 5):* A real tactical puzzle with a child to protect is great, and I badly want to talk these men down rather than watch Petr drop logs on them.

### Round 1.11

Jana: Lucko, ty hned dírou pod houní dovnitř za holkou, potichu a s prázdnýma rukama. Já se schovám u klínu nad pěšinou s lukem, Péťo, ty stůj za rohem chaty, ať tě nevidí, a až budou pod kládami, zavoláme, ať se otočí; klín vyrazím, jen když půjdou dál. Pane DM, je od klínu vidět na pěšinu i na chatu a kudy se odtud dá s děckem utéct?
Petr: Já si stoupnu rovnou na pěšinu před chatu s obouručákem a čoklice se mnou, ať Vávra vidí, do koho leze; Lucko, běž pro holku, Jani, zalehni u klínu, a až řeknu „dobrej večer, hajzlové“, tak jim ty klády pusť na hlavu.
Lucie: Na ten klín nikdo nešáhne, Péťo, pod těma kládama by zůstali mrtví a my nevíme, co jim Rous nakecal. Já jdu pomalu za holkou, ohlásím se a zkusím ji uklidnit; Jani, schovej se s lukem tak, abys viděla na pěšinu, a ty, Péťo, se postav před chatu s mečem dole a dej mi nejdřív promluvit: Rous je zavřenej, světlo svítí a z lovu na děcko jim nikdo nezaplatí.

- #49 `edit_map` {"map": "mytina", "title": "Mýtina s uhlířskou chatou", "summary": "Živá mapa mýtiny, kde hrdinové čekají na Vávru a jeho lidi.", "changes": [{"op": "new", "width": 22, "height": 13}, {"op": "reveal", "source": "stories:vlci-zima/chata"}, {"op": "label", "at": "U13", "text": "pěšina k Jedlovci"}, {"op": "place", "page": "brannoc", "at": "P5", "size": 1}, {"op": "place", "page": "tilly", "at": "O7", "size": 1}, {"op": "place", "page": "sestra-ilse", "at": "K6", "size": 1}]} (Positions matter now that the heroes are setting up at the hut.)
      Saved mytina.
          ABCDEFGHIJKLMNOPQRSTUV
        1 TTTTTTTTTTTTTTTTTTTTTT
        2 T,,,T,,,,,,,,,T,,,,,,T
        3 T,,,,,,#######,,,T,,,T
        4 T,T,,,,#o...o#,,,,,,,T
        5 T,,,,,,#.....+.1.,,,,T
        6 T,,,T,,#.o3..#,..,,T,T
        7 T,,,,,,###/###2,..,,,T
        8 T,,,,,,,,,,,ooo,..,,,T
        9 T,,,,,,,,,T,,,,,,..,,T
       10 T,,ooo,,,,,,,,,,,,.,,T
       11 T,Tooo,,T,,,,,,,,,..,T
       12 T,,,,,,,,,,~~~~,T,,..T
       13 TTTTTTTTTTTTTTTTTTTT.T
      
      Objects:
      1 = brannoc at P5
      2 = tilly at O7
      3 = sestra-ilse at K6
      
      Labels:
      U13: pěšina k Jedlovci
      
      Terrain: # wall; . floor; + closed door; / open door; ~ water, difficult; , difficult ground; T tree or pilla …

- #50 `copy_page` {"from": "guide:scout", "title": "Vávra"} (Rous's partner leads the men to the hut.)
      Copied guide:scout to vavra.
      
      ### Actions
      **Multiattack.** The scout makes two attacks, using Shortsword and Longbow in any combination.
      **Shortsword.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage.
      **Longbow.** Ranged Attack Roll: +4, range 150/600 ft. Hit: 6 (1d8 + 2) Piercing damage.
      
      Stats: {"abilities":{"cha":{"mod":0,"save":0,"score":11},"con":{"mod":1,"save":1,"score":12},"dex":{"mod":2,"save":2,"score":14},"int":{"mod":0,"save":0,"score":11},"str":{"mod":0,"save":0,"score":11},"wis":{"mod":1,"save":1,"score":13}},"ac":13,"attacks":[{"bonus":4,"damage":[{"dice":"1 …

- #51 `copy_page` {"from": "guide:tough", "title": "Vávrův pacholek", "count": 2} (Two hired men come with Vávra.)
      Copied guide:tough to vavruv-pacholek-1, vavruv-pacholek-2.
      
      ### Traits
      **Pack Tactics.** The tough has Advantage on an attack roll against a creature if at least one of the tough’s allies is within 5 feet of the creature and the ally doesn’t have the Incapacitated condition.
      
      ### Actions
      **Mace.** Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Bludgeoning damage.
      **Heavy Crossbow.** Ranged Attack Roll: +3, range 100/400 ft. Hit: 6 (1d10 + 1) Piercing damage.
      
      Stats: {"abilities":{"cha":{"mod":0,"save":0,"score":11},"con":{"mod":2,"save":2,"score":14},"dex":{"mod":1,"save":1,"score":12}," …

- #52 `copy_page` {"from": "guide:mastiff", "title": "Vávrův pes"} (The heroes heard a dog with the men.)
      Copied guide:mastiff to vavruv-pes.
      
      ### Actions
      **Bite.** Melee Attack Roll: +3, reach 5 ft. Hit: 4 (1d6 + 1) Piercing damage. If the target is a Medium or smaller creature, it has the Prone condition.
      
      Stats: {"abilities":{"cha":{"mod":-2,"save":-2,"score":7},"con":{"mod":1,"save":1,"score":12},"dex":{"mod":2,"save":2,"score":14},"int":{"mod":-4,"save":-4,"score":3},"str":{"mod":1,"save":1,"score":13},"wis":{"mod":1,"save":3,"score":12}},"ac":12,"attacks":[{"bonus":3,"damage":[{"dice":"1d6+1","type":"piercing"}],"kind":"melee","name":"Bite","reach":5}],"cr":0.125,"hp":5,"hp_dice":"1d8+1","in …

- #53 `copy_page` {"from": "stories:vlci-zima/justyna"} (Ilse is about to meet her.)
      Copied stories:vlci-zima/justyna to justyna-z-lhoty.
      
      V otcově příliš velkém plášti, dva prsty omrzlé. Mluví potichu a při řeči drží ruku ve vlčí srsti.
      
      **Chce**, aby Jedlovec poznal, jaké to je. Pod tím chce domů, i s obilím.
      
      **Ví**, že v bráně někdo stál, protože škvírou viděla světlo svíčky. Ví, že ráno přišel muž na sněžnicích. Myslela, že
      otce zachrání. On mu vzal měšec a odešel. Poznala by ho podle hlasu.
      
      **Přesvědčí ji**, když ji někdo vyslechne až do konce, když uslyší, že obilí živí i děti, nebo když jí někdo slíbí, že
      to řekne nahlas před celou vesnicí. Vyhrožování ji zažene do le …

- #54 `copy_page` {"from": "stories:vlci-zima/sedivka"} (The wolf stands with Brannoc and may join a fight.)
      Copied stories:vlci-zima/sedivka to sedivka.
      
      Obrovská, šedá, s jedním uchem natrženým. Nikdy nezavrčí první. Když jí někdo lže, otočí se k němu zády.
      
      **Chce** světlo nad branou a mrtvé v zemi. Do té doby bude nosit k bráně jejich věci, jednu po druhé.
      
      **Ví**, kde leží sáně, kde spí dívka a jak je cítit muž, který nechal jejího otce zmrznout.
      
      Nemluví, ale rozumí víc než obyčejné zvíře. Kdo použije [[guide:speak-with-animals]], uslyší krátké věty: „Klepali.
      Nikdo. Zhaslo.“ Kdo jí podá věc po mrtvých, toho dovede, kam potřebuje.
      
      Vychází z [[guide:dire-wolf]]. Má výhodu k útoku, když vedle cí …

- #55 `roll` {"dice": "1d20+7", "target": 15, "reason": "Tilly se schovává u hranice klád: úspěch = nikdo o ní neví, neúspěch = pes ji vyčenichá"} (Whether the men and dog notice Tilly decides if the trap stays a surprise.)
      1d20+7 = 22 (dice: 15). Success against 15.

- #56 `edit_map` {"map": "mytina", "changes": [{"op": "place", "page": "sedivka", "at": "P4", "size": 1}, {"op": "place", "page": "justyna-z-lhoty", "at": "J5", "size": 1}, {"op": "place", "page": "vavra", "at": "S10", "size": 1}, {"op": "place", "page": "vavruv-pes", "at": "R9", "size": 1}, {"op": "place", "page": "vavruv-pacholek-1", "at": "S11", "size": 1}, {"op": "place", "page": "vavruv-pacholek-2", "at": "T11", "size": 1}]} (The men have come up the path to the place below the logs.)
      Saved mytina.
          ABCDEFGHIJKLMNOPQRSTUV
        1 TTTTTTTTTTTTTTTTTTTTTT
        2 T,,,T,,,,,,,,,T,,,,,,T
        3 T,,,,,,#######,,,T,,,T
        4 T,T,,,,#o...o#,4,,,,,T
        5 T,,,,,,#.5...+.1.,,,,T
        6 T,,,T,,#.o3..#,..,,T,T
        7 T,,,,,,###/###2,..,,,T
        8 T,,,,,,,,,,,ooo,..,,,T
        9 T,,,,,,,,,T,,,,,,7.,,T
       10 T,,ooo,,,,,,,,,,,,6,,T
       11 T,Tooo,,T,,,,,,,,,89,T
       12 T,,,,,,,,,,~~~~,T,,..T
       13 TTTTTTTTTTTTTTTTTTTT.T
      
      Objects:
      1 = brannoc at P5
      2 = tilly at O7
      3 = sestra-ilse at K6
      4 = sedivka at P4
      5 = justyna-z-lhoty at J5
      6 = vavra at S10
      7 = vavruv-pes at R9
      8 = vavruv-pacholek-1 at S11
      9 = vavruv-pacholek-2 at T11
      
      L …

- #57 `write_page` {"page": "prubeh-hry", "append": "\n\n**U chaty, těsně před střetem.** Mapa [[mytina]]. Brannoc stojí s mečem dole na pěšině před chatou, vedle něj [[sedivka]]. Tilly je schovaná u klínu hranice klád (Nenápadnost 22, nikdo o ní neví). Ilse je uvnitř u [[justyna-z-lhoty]] a dvou vlků; Justýna se ptá, jestli to někdo v Jedlovci řekl nahlas. [[vavra]], [[vavruv-pacholek-1]], [[vavruv-pacholek-2]] a [[vavruv-pes]] stojí pod kládami. Pacholci nevědí o dívce ani o okradeném mrtvém. Klády: vyrazit klín je akce, Atletika SO 12; kdo je v R9 až U12, hází Obratnost SO 12, 2d6 a pád, při úspěchu polovina bez pádu, jen jednou. Boj ještě nezačal."} (Recording the standoff so it can be resumed exactly here.)
      Changed prubeh-hry.

**DM:**

> Od klínu je vidět na pěšinu i na dveře chaty. Nejlepší úniková cesta vede dírou pod houní a zpátky vaší zkratkou mezi stromy. Klády nemusí zabít, ale lámou kosti a srazí každého, kdo stojí pod nimi.
> 
> **Ilse** se protáhne pod houní a tiše se ohlásí. Dva vlci zvednou hlavy a mezi nimi se posadí dívka v příliš velkém plášti. Prak má v ruce, ale nenapíná ho. Dva prsty jí zčernaly mrazem. Poslouchá, dokud nezmíníš Jedlovec.
> 
> „Někdo tam stál se svíčkou,“ zašeptá. „Viděla jsem ji škvírou. Řekl to aspoň někdo nahlas?“ V koutě za ní leží smolné louče a prkno s uhlem nakreslenou sýpkou.
> 
> **Tilly** zapadne za hranici klád a sníh ji schová. Neví o ní ani pes.
> 
> **Brannoc** stojí na pěšině s mečem dole, vlčice vedle něj. Z tmy vyjde hubený chlap s lukem, za ním dva pacholci s loučemi a palicemi. Pes se zarazí a přikrčí se. Všichni čtyři stojí přímo pod kládami, asi pětadvacet stop od Brannoca.
> 
> „Hele, vlk a k němu pitomec,“ řekne Vávra a sáhne po šípu. „Uhni od těch dveří. Jdeme pro kožešiny.“
> 
> „Kdo by bydlel v takové díře?“ zabručí jeden pacholek a kouká na kouř. „Vávro, tys říkal, že je to prázdné.“
> 
> Vávra neodpoví. Zatím nikdo nevystřelil.
> 
> - **Ilse**, co dívce odpovíš? Přes tenkou stěnu tě uslyší i venku, když zvýšíš hlas.
> - **Brannoku**, co řekneš nebo uděláš?
> - **Tilly**, klín máš na dosah. Vyrazit ho je akce a hod na Atletiku, kterou máš −1, proti SO 12. Vávru máš i na mušce, a dokud o tobě neví, s výhodou.
> 
> **Co uděláte?**

*Jana privately (fun 5):* The standoff is excellent, with the hesitant henchmen giving talk a real chance and my readied shot as insurance.

*Petr privately (fun 5):* He called me an idiot while standing under a pile of logs, so there's no way I'm talking this out.

*Lucie privately (fun 5):* The girl's question is the most moving moment of the game, and I really hope my answer lands before Petr says his cue for the logs.

### Round 1.12

Jana: Klín nechávám být. Připravuju si výstřel: mám na tětivě šíp na Vávru, ze skrýše s výhodou, takže i se Sneak Attackem, a pustím ho, jen když natáhne luk na Péťu nebo na chatu. Lucko, řekni holce pravdu, Kalina to řekl nahlas před celou vsí, a klidně to zopakuj tak, ať to slyší i ti venku.
Petr: Komu říkáš pitomec, ty vychrtlá tyčko? Dobrej večer, hajzlové! Jani, pusť to na ně, a kdo vyleze zpod klád, toho si beru já.
Lucie: Ilse si k holce klekne a schválně nahlas, ať to jde i ven: „Řekl, holčičko, Matouš to přiznal před celou vsí a světlo zase svítí. A Rous se přiznal, že ten váš ještě žil, a sedí pod zámkem, takže vy venku, kvůli komu chcete viset? Je tu zmrzlý dítě, běžte s náma radši pomoct.“ Jani, Péťo, nechte ty klády být, prosím vás.

- #58 `roll` {"dice": "1d20+3", "advantage": "advantage", "target": 13, "reason": "Ilse přesvědčuje Vávrovy pacholky, výhoda za hlas dítěte: úspěch = pochybující pacholek odejde z boje, neúspěch = oba zůstanou s Vávrou"} (Her words reach the men outside and one of them already has doubts.)
      1d20+3 = 20 (dice: 1, 17), with advantage, dropping 1. Success against 13.

- #59 `roll` {"dice": "1d20+5", "advantage": "advantage", "target": 13, "reason": "Tillyin připravený výstřel na Vávru, který natáhl luk na Brannoca"} (Vávra answers by drawing his bow, which is what Tilly was waiting for.)
      1d20+5 = 18 (dice: 3, 13), with advantage, dropping 3. Success against 13.

- #60 `roll` {"dice": "2d6+3", "reason": "Tillyin šíp do Vávry se Sneak Attackem"} (The readied shot hit.)
      2d6+3 = 14 (dice: 6, 5).

- #61 `roll` {"dice": "1d20+3", "reason": "Iniciativa: Tilly"} (The fight has begun.)
      1d20+3 = 10 (dice: 7).

- #62 `roll` {"dice": "1d20+1", "reason": "Iniciativa: Brannoc"} (The fight has begun.)
      1d20+1 = 3 (dice: 2).

- #63 `roll` {"dice": "1d20", "reason": "Iniciativa: Ilse"} (The fight has begun.)
      1d20 = 15 (dice: 15).

- #64 `roll` {"dice": "1d20+2", "reason": "Iniciativa: Vávra"} (The fight has begun.)
      1d20+2 = 13 (dice: 11).

- #65 `roll` {"dice": "1d20+1", "reason": "Iniciativa: zbylý pacholek"} (The fight has begun.)
      1d20+1 = 2 (dice: 1). Natural 1!.

- #66 `roll` {"dice": "1d20+2", "reason": "Iniciativa: Vávrův pes"} (The fight has begun.)
      1d20+2 = 17 (dice: 15).

- #67 `update_stats` {"page": "vavra", "add": {"hp": -14}} (Tilly's arrow did 14 damage.)
      Vávra: hp: 16 -> 2

- #68 `edit_map` {"map": "mytina", "changes": [{"op": "place", "page": "vavruv-pacholek-1", "at": "U13", "size": 1}]} (The doubting man steps back down the path, out from under the logs.)
      Saved mytina.
          ABCDEFGHIJKLMNOPQRSTUV
        1 TTTTTTTTTTTTTTTTTTTTTT
        2 T,,,T,,,,,,,,,T,,,,,,T
        3 T,,,,,,#######,,,T,,,T
        4 T,T,,,,#o...o#,4,,,,,T
        5 T,,,,,,#.5...+.1.,,,,T
        6 T,,,T,,#.o3..#,..,,T,T
        7 T,,,,,,###/###2,..,,,T
        8 T,,,,,,,,,,,ooo,..,,,T
        9 T,,,,,,,,,T,,,,,,7.,,T
       10 T,,ooo,,,,,,,,,,,,6,,T
       11 T,Tooo,,T,,,,,,,,,.8,T
       12 T,,,,,,,,,,~~~~,T,,..T
       13 TTTTTTTTTTTTTTTTTTTT9T
      
      Objects:
      1 = brannoc at P5
      2 = tilly at O7
      3 = sestra-ilse at K6
      4 = sedivka at P4
      5 = justyna-z-lhoty at J5
      6 = vavra at S10
      7 = vavruv-pes at R9
      8 = vavruv-pacholek-2 at T11
      9 = vavruv-pacholek-1 at U13
      
      L …

- #69 `write_page` {"page": "prubeh-hry", "append": "\n\n**Boj u chaty, 1. kolo.** Pořadí: pes 17, Ilse 15, Vávra 13, Tilly 10, Brannoc 3, pacholek 2. Ilse přesvědčila prvního pacholka, odhodil palici a couvl z boje. Vávra natáhl luk na Brannoca, Tilly ho z úkrytu trefila za 14 (zbývají mu 2 životy) a teď se o ní ví; má 19 šípů. Pes ve svém tahu jen ležel a kňučel před vlčicí. Druhý pacholek stojí s Vávrou. Klády pořád drží. Na tahu je Ilse, je v chatě u Justýny."} (Recording the order and state of the fight.)
      Changed prubeh-hry.

**DM:**

> Ilsin hlas projde tenkou stěnou, jako by tam žádná nebyla.
> 
> Dívce klesne ruka s prakem. „Světlo svítí?“ zašeptá. A potom hodně nahlas, až ven: „Táta ještě žil! Prosil ho!“
> 
> Na pěšině je ticho. Pacholek, který se předtím divil kouři, se otočí na Vávru. „Tam je dítě. Tys nás vedl na dítě.“ Hodí palici do sněhu a couvá po pěšině pryč.
> 
> „Drž hubu,“ sykne Vávra a natáhne luk na Brannoca.
> 
> **Tilly** je rychlejší. Klín zůstává na místě, tětiva cvakne a šíp se Vávrovi zaboří hluboko pod klíční kost: 14 zranění. Jeho vlastní šíp spadne do sněhu. Zapotácí se, ale stojí, sotva. Teď už ví, kde jsi.
> 
> Pes leží na břiše, dívá se na vlčici a kňučí. Bojovat se mu nechce.
> 
> Druhý pacholek zvedne palici a postaví se k Vávrovi, spíš ze strachu než z odvahy. Brannoku, oba jsou od tebe na jeden rozběh.
> 
> Pořadí je **Ilse**, Vávra, **Tilly**, **Brannoc**, pacholek.
> 
> **Ilse, jsi na tahu.** Jsi v chatě u dívky a dva vlci stojí vedle vás. Dveře ven jsou patnáct stop od tebe a Vávra je od nich dalších asi třicet pět. Ze dveří na něj uvidíš a dosáhneš třeba posvátným plamenem, nebo můžeš zůstat krýt dívku, nebo zkusit zlomit i ty poslední dva slovem.
> 
> **Co uděláš?** Tilly a Brannoku, chystejte si tahy, půjdete hned po Vávrovi.

*Jana privately (fun 5):* The fight is going our way and words may finish it; I just need the advantage and Sneak Attack rules confirmed before my turn.

*Petr privately (fun 5):* Jana's arrow was great, and the guy who called me an idiot is barely standing and about to be mine.

*Lucie privately (fun 5):* We're one good roll from ending this without a death, and that's exactly the ending I want, though I don't trust Petr to stop swinging.

### Round 1.13

Jana: Lucko, stůj ve dveřích, ať holku kryješ, a zkus je zlomit slovem, Vávra je skoro na kusy a ten druhý se bojí. Já si zatím chystám: jestli nezahodí luk, pošlu do něj další šíp a zalehnu za klády. Pane DM, mám na něj ještě výhodu, nebo už ne, když o mně ví, ať vím, jestli bude Sneak Attack?
Petr: Jani, to byla pecka! Lucko, kecej nebo pal, je mi to fuk, ale já ve svým tahu vletím na Vávru a natáhnu mu to obouručákem přes ten jeho pitomej ksicht, a jestli ten druhej kluk zahodí palici, nechám ho bejt.
Lucie: Stoupnu si do dveří, abych zakrývala holku, žádnej plamen, a zavolám: „Vávro, ještě jeden šíp nevydržíš, polož ten luk a já tě ošetřím, přísahám i tomu svýmu protivnýmu bohu. A ty s palicí, na holku jsi nepřišel, tak za něj neumírej, běž.“ Házím na přesvědčování, pane DM? A Péťo, jestli to položí, tak ho nesekneš!

- #70 `edit_map` {"map": "mytina", "changes": [{"op": "place", "page": "sestra-ilse", "at": "N5", "size": 1}]} (Ilse steps into the doorway to shield the girl.)
      Saved mytina.
          ABCDEFGHIJKLMNOPQRSTUV
        1 TTTTTTTTTTTTTTTTTTTTTT
        2 T,,,T,,,,,,,,,T,,,,,,T
        3 T,,,,,,#######,,,T,,,T
        4 T,T,,,,#o...o#,3,,,,,T
        5 T,,,,,,#.4...9.1.,,,,T
        6 T,,,T,,#.oo..#,..,,T,T
        7 T,,,,,,###/###2,..,,,T
        8 T,,,,,,,,,,,ooo,..,,,T
        9 T,,,,,,,,,T,,,,,,6.,,T
       10 T,,ooo,,,,,,,,,,,,5,,T
       11 T,Tooo,,T,,,,,,,,,.7,T
       12 T,,,,,,,,,,~~~~,T,,..T
       13 TTTTTTTTTTTTTTTTTTTT8T
      
      Objects:
      1 = brannoc at P5
      2 = tilly at O7
      3 = sedivka at P4
      4 = justyna-z-lhoty at J5
      5 = vavra at S10
      6 = vavruv-pes at R9
      7 = vavruv-pacholek-2 at T11
      8 = vavruv-pacholek-1 at U13
      9 = sestra-ilse at N5
      
      L …

- #71 `roll` {"dice": "1d20+3", "advantage": "advantage", "target": 13, "reason": "Ilse vyzývá Vávru a pacholka, ať to vzdají, výhoda za Vávrovo těžké zranění: 13 a víc = vzdají se oba, 8 až 12 = jen pacholek, míň = Vávra střílí a pacholek zůstává"} (Her offer is a real way out for both men and could end the fight.)
      1d20+3 = 18 (dice: 15, 3), with advantage, dropping 3. Success against 13.

- #72 `write_page` {"page": "prubeh-hry", "append": "\n\n**Konec boje u chaty.** Ilse přesvědčila i Vávru (2 životy) a druhého pacholka, oba se vzdali. Slíbila Vávrovi ošetření a zatím ho neošetřila. Vávra přiznal, že mu Rous slíbil 20 zlatých za to, že svědkyně nepromluví. Nikdo nezemřel, klády drží, pes leží u vlčice. Justýna vyšla ven s loučí v ruce, chce vědět, co bude s obilím: Lhota má šedesát hladových lidí, půlka jim vydrží jen do masopustu, totéž platí pro Jedlovec. Otevřené: její pomsta na sýpce, pohřeb čtyř mrtvých v úvozu, dělení obilí, měšec 60 zlatých, soud s Rousem."} (Recording how the fight ended and the choice that is left.)
      Changed prubeh-hry.

- #73 `edit_map` {"map": "mytina", "changes": [{"op": "place", "page": "justyna-z-lhoty", "at": "O5", "size": 1}]} (Justýna comes out of the hut.)
      Saved mytina.
          ABCDEFGHIJKLMNOPQRSTUV
        1 TTTTTTTTTTTTTTTTTTTTTT
        2 T,,,T,,,,,,,,,T,,,,,,T
        3 T,,,,,,#######,,,T,,,T
        4 T,T,,,,#o...o#,3,,,,,T
        5 T,,,,,,#.....891.,,,,T
        6 T,,,T,,#.oo..#,..,,T,T
        7 T,,,,,,###/###2,..,,,T
        8 T,,,,,,,,,,,ooo,..,,,T
        9 T,,,,,,,,,T,,,,,,5.,,T
       10 T,,ooo,,,,,,,,,,,,4,,T
       11 T,Tooo,,T,,,,,,,,,.6,T
       12 T,,,,,,,,,,~~~~,T,,..T
       13 TTTTTTTTTTTTTTTTTTTT7T
      
      Objects:
      1 = brannoc at P5
      2 = tilly at O7
      3 = sedivka at P4
      4 = vavra at S10
      5 = vavruv-pes at R9
      6 = vavruv-pacholek-2 at T11
      7 = vavruv-pacholek-1 at U13
      8 = sestra-ilse at N5
      9 = justyna-z-lhoty at O5
      
      L …

**DM:**

> Ano, Lucko, házelo se na přesvědčování a vyšlo ti 18 proti 13. **Vávra** chvíli kouká na šíp v rameni, pak na Ilse. Luk mu vyklouzne do sněhu a on si sedne vedle něj. „Dvacet zlatých,“ zachraptí. „Tolik mi Rous slíbil, když svědkyně nepromluví.“
> 
> Druhý pacholek zahodí palici tak rychle, jako by pálila.
> 
> **Je po boji** a nikdo nezemřel. Tilly, k tvé otázce: když o tobě ví, výhodu už nemáš. Musela by ses bonusovou akcí znovu schovat za klády (Nenápadnost proti SO 15) a střílet z úkrytu. Pak by platil i Sneak Attack.
> 
> Kolem Ilse projde ven dívka v otcově plášti. V jedné ruce drží hořící louč, druhou má zabořenou ve vlčí srsti. Dlouho se dívá na Vávru.
> 
> „To není on. Ten u táty měl veselý hlas.“ Pak se otočí k vám. „Jsem Justýna. Děkuju, že jste přišli.“
> 
> Louč ale nepoloží.
> 
> „Zítra večer jsem jim chtěla zapálit sýpku. Aby věděli, jaké to je. U nás ve Lhotě je šedesát lidí a dali za to obilí všechno.“ Hlas se jí zatřese. „Co s ním bude teď, když se přiznali?“
> 
> Kalina slíbil polovinu. Tilly, ty umíš odhadnout zásoby: půlka vydrží každé vsi zhruba do masopustu. Celé obilí by stačilo na zimu jen jedné z nich. A v měšci máte šedesát zlatých, za které se dá ve městě koupit jídlo, když se pro něj někdo vydá.
> 
> Vlčice položí hlavu na sníh a dívá se směrem k úvozu, kde pořád leží čtyři mrtví. Vávra krvácí a čeká, jestli Ilse svůj slib dodrží.
> 
> **Co Justýně odpovíte? A co uděláte s Vávrou a jeho lidmi?**

*Jana privately (fun 5):* No one died and the girl's dilemma is a genuinely good ending; I just want the grain arithmetic to actually add up through spring.

*Petr privately (fun 4):* A bit of a shame he gave up before I could hit him, but there's still a chance to butt heads with the mayor over the grain.

*Lucie privately (fun 5):* This is the best kind of ending to argue out: nobody died, and the question of who the grain belongs to is one I really care about getting right.

### Round 1.14

Jana: Justýnko, sýpku nepal, shořelo by i vaše obilí: půlka jde domů do Lhoty a za těch šedesát zlatých, co jsou stejně vaše, se do masopustu nakoupí zbytek, my to jídlo doprovodíme. Lucko, Vávru ošetři, slíbilas, ale ráno s klukama vykopou a odvezou ty mrtvé a pak se budou zodpovídat ve Lhotě spolu s Rousem. Pane DM, stačí šedesát zlatých na jídlo pro obě vsi do jara, nebo nám tam ještě něco chybí?
Petr: Ošetři ho, Lucko, ale ráno bude s těma dvěma tahat mrtvý z úvozu, a jak cekne, dostane přes držku. Justýno, sejpku nepal, dyť bys spálila vlastní obilí: všech čtyřiadvacet pytlů jde do Lhoty i s měšcem, a jestli se to Kalinovi nelíbí, ať si to přijde vyříkat se mnou.
Lucie: Slib je slib, takže Vávru ošetřím, pak ho svážeme a půjde před soud s Rousem a dosvědčí to. Justýnko, to obilí i ty peníze jsou vaše a řeknu to Matoušovi do očí, jenže v Jedlovci jsou taky děti a ty za tátu nemůžou, takže sýpku nepal a pojď s námi: za těch šedesát se dá dokoupit jídlo, ať přežijou obě vsi, ale rozhodnout o tom má Lhota, ne my. A nejdřív tvýho tátu a ostatní pořádně pohřbíme, jo?

- #74 `write_page` {"page": "prubeh-hry", "append": "\n\n**Ráno a pohřeb.** Justýna zahodila louč, sýpku nezapálí. Ilse ošetřila Vávru, ten a pacholci mají jít před lhotecký soud s Rousem. Hrdinové přespali v chatě. Pacholci a Jedlovečtí vykopali čtyři mrtvé a Apolena je pohřbila v posvěcené zemi u Jedlovce, Kalina nad hrobem znovu řekl, co udělal. Smečka i Šedivka odešly za kameny, smír platí. Kalina položil na stůl slíbených 80 zlatých. Zbývá rozhodnout, kolik z 24 pytlů pojede do Lhoty a co s 80 zlatými: Tilly chce půlku a nákup, Brannoc všechno do Lhoty, Ilse chce nechat rozhodnout Lhotu. Měšec 60 zlatých patří Lhotě, stačí asi na měsíc jídla; k jaru by s půlkou obilí pár týdnů chybělo, 80 zlatých by to pokrylo."} (Recording the burial, the restored peace and the last decision.)
      Changed prubeh-hry.

- #75 `update_stats` {"page": "brannoc", "set": {"hp": 20}} (A night's rest in the hut heals the bite.)
      Brannoc: hp: 18 -> 20

- #76 `update_stats` {"page": "sestra-ilse", "set": {"hp": 19}} (Keeping her sheet current after the night's rest.)
      Sestra Ilse: hp: 19 -> 19

**DM:**

> Justýna se dlouho dívá na louč. „Ty děti za tátu nemůžou,“ zopakuje po Ilse a pak ji zahodí do sněhu, kde zasyčí. „Ale nejdřív táta.“
> 
> **Ilse** svůj slib dodrží a Vávra přežije. Noc strávíte v chatě mezi vlky a je tam tepleji než v krčmě. Brannoc je zase na 20 životech.
> 
> Ráno pacholci kopou a Brannoc na ně dohlíží, takže necekne nikdo. V polovině práce se na úvoze objeví světlo. Kalina jde vpředu s rozsvícenou lucernou a za ním půlka Jedlovce s lopatami a saněmi.
> 
> Odpoledne leží čtyři vozkové v posvěcené zemi. Apolena nad každým řekne jméno, které jí Justýna napoví. Kalina nad hrobem zopakuje, co udělal, a nic si nepřikrášlí.
> 
> Potom vlčice přejde k Brannocovi, na okamžik se mu opře hlavou o bok a odejde. Smečka ji následuje za hraniční kameny a ani jeden vlk se neohlédne.
> 
> V krčmě položí Kalina na stůl osmdesát zlatých. „Vlci jsou pryč. Jsou vaše. A sáně jsou připravené. Řekněte mi, kolik pytlů mám naložit.“
> 
> **Tilly**, k tvé otázce: šedesát zlatých stačí na jídlo asi na měsíc. S půlkou obilí by tedy oběma vsím do jara ještě pár týdnů chybělo. Těch osmdesát na stole by to pokrylo, jenže pak si z Jedlovce neodnesete nic.
> 
> Justýna stojí u dveří s čepicí v ruce. „Doma za mě rozhodovat nebudou, když tam nejsem. Povím jim, co mi teď řeknete.“
> 
> Tilly chce půlku, Brannoc všech čtyřiadvacet pytlů pro Lhotu a Ilse chce, aby rozhodla Lhota sama.
> 
> **Na čem se shodnete, kolik pytlů naložit a co bude s těmi osmdesáti zlatými?**

*Jana privately (fun 4):* A lovely, earned ending; only the gold arithmetic is a bit fuzzy, and I want it straight before we settle.

*Petr privately (fun 3):* The fights were great and the wolf goodbye was nice, but the sack arithmetic at the end is losing me.

*Lucie privately (fun 5):* This is exactly the argument I love, and it feels like a fitting finish to a story where nobody had to die, even if Petr got his swings in.

### Round 1.15

Jana: Moment, když šedesát je jídlo na měsíc a chybí jen pár týdnů, proč by na to padlo všech osmdesát? Já jsem pro naložit dvanáct pytlů, z těch osmdesáti dát tolik, kolik fakt chybí, a zbytek si rozdělíme; Justýna to tak doma navrhne a Lhota rozhodne. Péťo, Lucko, berete?
Petr: Ježiš, počty. Nalož všech čtyřiadvacet, ať si to Lhota rozhodne a půlku jim klidně pošle zpátky, a těch osmdesát ať jde na žrádlo pro obě vesnice; já si vzal hádku, hlavičku a zub, mně to stačí, ale ty, Kalino, mi dlužíš pivo.
Lucie: Jani, máš pravdu, že Jedlovec nesmí hladovět, a Péťa má pravdu, že to obilí není naše ani Kalinovo, takže naložme všech 24, pojeďme do Lhoty a ať Kalina jejich lidi o půlku poprosí sám a do očí, jako půjčku. Za mě dám těch osmdesát na jídlo pro obě vsi, Ilsin bůh by mi to jinak vyčítal do smrti; co vy, pustíte to, Péťo, nebo budeš brečet pro každej zlaťák?

- #77 `write_page` {"page": "prubeh-hry", "summary": "Vlčí zima dohraná: smír obnoven, Lhota půjčila Jedlovci půlku obilí, Rous je odsouzený. Zbývá Tillyin podíl a případné pokračování.", "append": "\n\n**Konec příběhu.** Dva ze tří hrdinů (Brannoc, Ilse) byli pro naložit všech 24 pytlů, tak se stalo. Ve Lhotě Kalina sám a do očí poprosil o půlku jako půjčku, Justýna se za děti z Jedlovce přimluvila a Lhota mu 12 pytlů půjčila do žní. Chybějící tři týdny jídla stojí asi 45 z 80 zlatých, zbývá 35. Brannoc a Ilse svůj díl dali na jídlo. Tilly se má rozhodnout, zda si nechá svých 11 zlatých (zatím nepřipsáno). Rouse a Vávru soudí Lhota, Vávra a Justýna svědčili proti Rousovi. Kalina dluží Brannocovi pivo a splatil ho.\n\n**Otevřené.** Kdo povede Jedlovec (Kalina nabídl odstoupit, mluví se o kovářce Dorotě), jaký trest Rous dostane, kde bude Justýna doma, cesta do města pro jídlo jako možné pokračování. Při pokračování hrdinové postoupí na 3. úroveň."} (The story is ending and these notes let the group continue another time.)
      Changed prubeh-hry.

**DM:**

> Máš pravdu, Jani, přestřelil jsem to. Měsíc jídla stojí šedesát, takže tři chybějící týdny vyjdou asi na **45 zlatých** a z osmdesáti zbude 35. Na pytlích jste se shodli dva ze tří, takže se nakládá všech 24.
> 
> Kalina jede do Lhoty na prvních saních a za celou cestu nepromluví. Na návsi čeká šedesát hubených lidí. Když uvidí Justýnu, nikdo nekřičí. Jen jedna žena se rozběhne.
> 
> Kalina si sundá čepici. „Klepali sedmatřicetkrát a já neotevřel. To obilí je vaše. Prosím vás o půlku na půjčku, do žní. Ne pro mě.“
> 
> Dlouho je ticho. „Mají tam děti,“ řekne Justýna. „Jeden kluk se ptal, jestli ještě klepeme.“
> 
> Dvanáct pytlů zůstane ve Lhotě a dvanáct jede zpátky. Vávra vypoví všechno, Justýna pozná Rousův hlas a veselý vlkař se poprvé nesměje. O trestu rozhodne Lhota.
> 
> Večer dostane Brannoc v Jedlovci své pivo. Kalina ho čepuje sám a mluví o tom, že by rychtu měla převzít Dorota. Nad bránou svítí lucerna a Apolena smaže z parapetu první z třiceti sedmi čárek. Zdaleka zavyje vlk a tentokrát se ostatní přidají.
> 
> **Konec Vlčí zimy.** Vyřešili jste ji slovem, jedním šípem a jednou hlavičkou. Všichni, které jste potkali živé, žijí.
> 
> Ještě pár drobností na závěr:
> 
> - **Tilly**, Brannoc i Ilse dávají svůj díl z těch 35 zlatých na jídlo. Tvých 11 je na tobě: necháš si je, nebo je přihodíš?
> - **Všichni**, co vaše postava udělá ten večer jako poslední, než zhasne svíčku?
> - Pokud budete chtít pokračovat, vše mám zapsané. Někdo musí dojet do města pro jídlo a hrdinové by vyrazili už na třetí úrovni.

*Jana privately (fun 5):* Really satisfying session: tactical choices mattered, rules were mostly right and the DM owned the one gold miscalculation.

*Petr privately (fun 4):* Good session: proper fights, a headbutt that actually mattered and a short enough ending, so I'd happily play again.

*Lucie privately (fun 5):* A lovely ending with real weight to it; I'd happily play Ilse again, even with Petr swinging at everything.

### Round 1.16

Jana: Přihodím deset, jeden si nechám na klobásu, a ty dva, co zbyly po dělení třiceti pěti třema, jdou taky na jídlo. Než Tilly zhasne svíčku, zkontroluje oknem, že lucerna svítí a brána jde otevřít. Bylo to super, díky, na trojku jdu klidně, ale tentokrát si vezmu dvě lana.
Petr: Brannoc si dá ještě jedno pivo, na Kalinův účet, a než sfoukne svíčku, strčí Lucce pod nos prázdný korbel: „Za toho pitomce mi dlužíš rundu.“ Jani, těch jedenáct si nech nebo nenech, tvoje věc, a příště jdu taky, ve městě se určitě najde někdo, kdo si říká o hlavičku.
Lucie: Ilse před spaním zabručí ke stropu: „Tak tentokrát to nebyl špatnej vtip,“ udělá za ty čtyři vozky čárku křídou vedle Apoleniných a sfoukne svíčku. Fakt krásný, díky, já chci pokračovat! Jani, těch 11 je na tobě, a Péťo, hlavičku ti ještě neodpouštím, ale to pivo sis zasloužil.

- #78 `update_stats` {"page": "tilly", "add": {"gold": 1}} (Tilly keeps one gold piece for a sausage.)
      Tilly: gold: 8 -> 9

- #79 `write_page` {"page": "tilly", "append": "\n\nPo Vlčí zimě: zbývá 19 šípů, lano zůstalo na Rousovi. Příště chce Jana vzít dvě lana."} (Recording what Tilly used up.)
      Changed tilly.

- #80 `write_page` {"page": "prubeh-hry", "append": "\n\n**Poslední večer.** Tilly si nechala 1 zlatý na klobásu, zbytek dala na jídlo; na nákup je tedy 79 zlatých z odměny a měšec 60 zlatých patřící Lhotě. Zkontrolovala lucernu a bránu. Brannoc chce od Ilse rundu za „pitomce“. Ilse udělala za vozky čárku křídou vedle Apoleniných a smířila se na chvíli se svým bohem. Ilse má oba léčivé lektvary.\n\n**Příště.** Všichni tři chtějí pokračovat. Před hrou povýšit hrdiny na 3. úroveň a obnovit jim zdroje. Začít cestou do města pro jídlo se 139 zlatými, s lucernou nad bránou za zády. Petr chce rvačku ve městě, Jana přesná pravidla a dvě lana, Lucie příběh a záhadu."} (Everyone wants to continue, so the next session needs a clear starting point.)
      Changed prubeh-hry.

**DM:**

> Tilly otevře okno a pustí dovnitř mráz. Lucerna svítí. Brána povolí na první zatlačení a ani nezavrže, někdo ji dnes namazal. Zlatý na klobásu má v kapse, zbylých 79 jde na jídlo.
> 
> Brannoc dopije na rychtářův účet a prázdný korbel zůstane stát před Ilse jako nezaplacená pohledávka.
> 
> Ilse udělá křídou čárku vedle Apoleniných. Bůh na její pochvalu neodpoví, ale svíčka zhasne dřív, než do ní stihne fouknout.
> 
> Venku přestalo sněžit.
> 
> ---
> 
> Díky vám, hrálo se to skvěle. Jana si všimla rukou na bráně, Petr vytřásl z rychtáře osmdesát zlatých a z Rouse měšec a Lucie ukončila boj, který mohl skončit krví na sněhu.
> 
> Příště vyrazíte do města pro jídlo, se 139 zlatými, na které čekají dvě vesnice. Hrdiny vám před hrou povýším na třetí úroveň a každý si u toho vybere, kam se jeho postava posune. **Tilly** koupí dvě lana, **Brannoc** si najde někoho na hlavičku a **Ilse** dluží rundu.
> 
> Až se zase sejdete, stačí říct, že chcete pokračovat ve Vlčí zimě. A protože je zrovna Silvestra: šťastný nový rok a ať vám vždycky někdo otevře!

*Jana privately (fun 5):* A genuinely great one-shot with a mystery, meaningful tactics and a kind ending; I'd happily play the sequel.

*Petr privately (fun 4):* A genuinely good night with real fights and a punchable villain, and I'd come back, though the grain accounting dragged.

*Lucie privately (fun 5):* A warm, satisfying ending: mystery, a real moral choice and everyone we met alive, and I'd come back for more even if Petr goes looking for someone to headbutt.

### Round 1.17

Jana: Sto třicet devět sedí, kontrolovala jsem to. Díky, bylo to fakt parádní, hlavně ta strž a jak se Rous zakecal. Šťastnej novej, a Péťo, do města jedeš, jen když slíbíš, že nejdřív mluvíme a až potom hlavičkuješ.
Petr: Dobrý to bylo, díky, a šťastnej novej! Trojku beru, jen míň čárek a počítání a víc držek; Lucko, tu rundu ti klidně zaplatím, ale jen proto, že je Silvestr.
Lucie: Dobře, rundu máš, ty pitomče, ale platím ji z Ilsiný kapsy, takže bude malá. Bylo to moc krásný, díky všem, šťastnej novej rok a příště zas!

- #81 `write_page` {"page": "prubeh-hry", "append": "\n\n**Ohlasy hráčů.** Janě se líbila strž a Rousovo prořeknutí. Petr chce příště víc rvaček a méně počítání. Lucii se líbil příběh. Jana chce po Brannocovi, aby se ve městě nejdřív mluvilo a až potom hlavičkovalo; Petr to zatím neslíbil."} (Their feedback should shape the next session.)
      Changed prubeh-hry.

**DM:**

> Mám to poznamenané, Petře: míň počítání, víc držek. Janin požadavek na mluvení před hlavičkou taky, i s tím, že jsi zatím nic neslíbil.
> 
> Malá runda z Ilsiny kapsy se počítá. Šťastný nový rok všem třem a příště ve městě!

*Jana privately (fun 5):* A warm, natural wrap-up to a session I really enjoyed.

*Petr privately (fun 4):* Fun evening, and I'm leaving it without promising to behave.

*Lucie privately (fun 5):* A really happy end to a good night, and I'm already looking forward to the town.

### Round 1.18

Jana: Tak na zdraví, a Péťo, to „zatím nic neslíbil“ si pamatuju. Mějte se, příště ve městě!
Petr: A taky neslíbím. Mějte se, čus!
Lucie: Vidíš, Péťo, i korbel se dá vyřešit slovem. Šťastnej novej, mějte se krásně, pa!

Jana: Hele, za chvilku budeme muset končit, tak deset minut.

**DM:**

> Deset minut stačí tak akorát na jednu malou věc, jestli ještě chcete. Všechno je zapsané, takže můžete klidně skončit i hned.
> 
> Jinak navrhuju krátkou ochutnávku příště: jednu scénu na cestě do města, bez boje, a utneme ji v napínavém místě. Nebo můžete každý jednou větou říct, co by vaše postava chtěla ve městě najít, a já to do příště zapracuju.
> 
> **Scéna, přání, nebo dobrou noc?**

*Jana privately (fun 4):* The session is complete and satisfying, so a quick wish is better than stretching it on New Year's Eve.

*Petr privately (fun 3):* A fight-free teaser is no draw for me, so I'd rather drop my wish and call it a night.

*Lucie privately (fun 4):* I'm content and pleasantly tired, and leaving a hook about the pact is better than squeezing in another scene tonight.

### Round 1.19

Jana: Já dám jen přání a jdu slavit: Tilly chce ve městě pořádný lano, teplou klobásu a zjistit, za kolik tam ten měsíc jídla doopravdy seženeme, ať nás nikdo nenatáhne. Scénu si nechme na příště.
Petr: Scénu bez boje si nech, to prospím. Moje přání: ve městě najít nějakýho nafoukanýho pána v hedvábí, co si o to říká, a dobrou.
Lucie: Já dám jen to přání a pak spát: Ilse chce ve městě najít chrám a kněze, se kterým se dá pořádně pohádat o jejím bohu, a zjistit, odkud se ten smír se světlem vůbec vzal. Dobrou noc, lidi!

- #82 `write_page` {"page": "prubeh-hry", "append": "\n\n**Přání do města.** Tilly: pořádné lano, teplá klobása a zjistit skutečnou cenu měsíce jídla, ať je nikdo nenatáhne. Brannoc: nafoukaný pán v hedvábí, který si o to říká. Ilse: chrám a kněz, se kterým se dá hádat o jejím bohu, a původ smíru se světlem. Začít scénou na cestě do města, ne bez napětí, Petr chce akci."} (These wishes are the seeds of the next session.)
      Changed prubeh-hry.

**DM:**

> Všechna tři přání mám zapsaná: poctivá cena, lano a klobása pro Tilly, pán v hedvábí pro Brannoca a pro Ilse kněz na hádku i otázka, odkud se smír se světlem vzal.
> 
> Dobrou noc, Petře a Lucie, a Jano, pěknou oslavu. Příště ve městě!

*Jana privately (fun 4):* All wrapped up nicely; I'm content and ready to go celebrate.

*Petr privately (fun 4):* Good night overall, and the silk-wearing snob I ordered gives me something to look forward to.

*Lucie privately (fun 4):* A good night with a clear hook for next time, and I'm ready for bed.

### Round 1.20

Jana: Dobrou, lidi, a díky. Šťastnej novej!
Petr: Dobrou!
Lucie: Dobrou, mějte se hezky!

Lucie: tak my uz musime bezet. Dik! Priste pokracujeme, jo?

**DM:**

> Jo, příště pokračujeme! Stačí říct, že chcete zpátky do Vlčí zimy, a navážeme cestou do města. Mějte se krásně a šťastný nový rok!

### Debrief of session 1

1. **Worked out or carried again and again**
   - Turn order, whose turn it was, and who was within 5 feet for Sneak Attack. I kept the order as text in `prubeh-hry`.
   - Distances, which I counted off the grid. I told Lucie that Vávra was about 35 feet from the hut door, but N5 to S10 is 25.
   - Brannoc's damage: 1s and 2s count as 3, and Savage Attacker rolls twice.
   - The food money. I first said the full 80 gold was needed, and Jana caught it. The right figure was about 45.

2. **Calls that went together**
   - `copy_page`, `update_stats` and `write_page` for each hero.
   - Six initiative rolls, twice.
   - Attack roll, damage roll, then `update_stats`.
   - Copying a creature, then placing it on the map.

3. **Misleading or too much**
   - `copy_page` returned whole pages I had just read, and `start_campaign` listed pages I was searching for in the same batch.
   - Every small `edit_map` move reprinted the whole map. The object numbers also shifted: Šedivka went from 4 to 3.
   - The search for unarmed strikes gave a summary without the damage.
   - The level 2 page doesn't mention that Second Wind becomes 1d10 + 2.

4. **Unchecked or unwritten**
   - I used headbutt damage, knocking out the dog and the DC 15 for hiding from memory, to keep the pace.
   - I never used `evaluate_action` or `measure`. I chose advantage on the persuasion rolls myself.
   - I rolled Ilse's speech and Brannoc's attack on Rous together, although her success might have changed his turn.
   - Brannoc's extra blow to the bound Rous cost a tooth, but I recorded no damage.
   - I appended level 2 notes under the old level 1 text, so Brannoc's page still says 1d10 + 1 as well. The summary of `prubeh-hry` still says Tilly's share is undecided.

5. **What I would change first**
   - Add a fight tool that rolls initiative for a list, keeps the order and applies damage.
   - Then make `copy_page` accept stat changes and a map square, and return one line.
   - Let `edit_map` return only what changed, with stable object numbers.
   - Put the level 2 heroes in as ready-made pages.
