//! Traductions : français, anglais, italien, castillan, valencien, irlandais.
//!
//! Chaque texte de l'interface est une clé [`T`] ; [`tr`] donne sa traduction. `{}` marque un nombre ou un
//! mot à insérer (voir [`fill`]).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
    It,
    Es,
    Va,
    Ga,
}

impl Lang {
    pub const ALL: [Lang; 6] = [Lang::Fr, Lang::En, Lang::It, Lang::Es, Lang::Va, Lang::Ga];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::It => "it",
            Lang::Es => "es",
            Lang::Va => "va",
            Lang::Ga => "ga",
        }
    }

    /// Nom de la langue, dans la langue elle-même.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Fr => "Français",
            Lang::En => "English",
            Lang::It => "Italiano",
            Lang::Es => "Castellano",
            Lang::Va => "Valencià",
            Lang::Ga => "Gaeilge",
        }
    }

    /// Reconnaît un code de langue (« fr-FR », « ca-ES-valencia », « ga »…).
    pub fn from_code(code: &str) -> Option<Lang> {
        let c = code.trim().to_ascii_lowercase().replace('_', "-");
        if c.is_empty() {
            return None;
        }
        if c.starts_with("va") || c.starts_with("ca") {
            return Some(Lang::Va);
        }
        let base = c.split('-').next().unwrap_or("");
        match base {
            "fr" => Some(Lang::Fr),
            "en" => Some(Lang::En),
            "it" => Some(Lang::It),
            "es" | "gl" | "eu" => Some(Lang::Es),
            "ga" => Some(Lang::Ga),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum T {
    Tagline,
    Play,
    Endless,
    Levels,
    Back,
    Sound,
    Music,
    Shapes,
    Fast,
    Vibrations,
    Language,
    Difficulty,
    Easy,
    Normal,
    Hard,
    Expert,
    LevelN,
    Chapter2Locked,
    Chapter3Locked,
    ChapterN,
    EndlessN,
    CampaignDone,
    TierHard,
    TierVeryHard,
    Undo,
    PlusSlot,
    Magnet,
    Last,
    Bravo,
    Next,
    Menu,
    BonusWon,
    Jam,
    LoseReason,
    LoseNoMove,
    LoseLostSeat,
    BarriersIntro,
    GroupsIntro,
    BenchIntro,
    BenchTaken,
    BenchGroup,
    Retry,
    Replay,
    RescueUndo,
    RescueSlot,
    RescueMagnet,
    InReserve,
    NoRescue,
    NoBooster,
    BonusNew,
    BonusUndoDesc,
    BonusSlotDesc,
    BonusMagnetDesc,
    BonusGift,
    GotIt,
    BonusUnlocked,
    BoosterLocked,
    Star2Rule,
    Star3Rule,
    Star3RuleOne,
    StarsHint,
    ExpertNeedStars,
    Shop,
    TabCars,
    TabLot,
    TabCrowd,
    TabWin,
    TabBonus,
    Equipped,
    Equip,
    AfterWins,
    Buy,
    NotEnoughStars,
    ReserveFull,
    FeatVeryHard,
    FeatHard10,
    FeatChapter2,
    FeatExpert,
    ReserveStar,
    ResumeThere,
    Tuto1,
    Tuto1b,
    Tuto2,
    Tuto3,
    Tutorial,
    HintGarage,
    HintLocked,
    HintLong,
    HintHelp,
    HintFirst,
    HintGoal,
    HintSit,
}

impl T {
    #[cfg_attr(not(test), allow(dead_code))]
    pub const ALL: [T; 92] = [
        T::Tagline,
        T::Play,
        T::Endless,
        T::Levels,
        T::Back,
        T::Sound,
        T::Music,
        T::Shapes,
        T::Fast,
        T::Vibrations,
        T::Language,
        T::Difficulty,
        T::Easy,
        T::Normal,
        T::Hard,
        T::Expert,
        T::LevelN,
        T::Chapter2Locked,
        T::Chapter3Locked,
        T::ChapterN,
        T::EndlessN,
        T::CampaignDone,
        T::TierHard,
        T::TierVeryHard,
        T::Undo,
        T::PlusSlot,
        T::Magnet,
        T::Last,
        T::Bravo,
        T::Next,
        T::Menu,
        T::BonusWon,
        T::Jam,
        T::LoseReason,
        T::LoseNoMove,
        T::LoseLostSeat,
        T::BarriersIntro,
        T::GroupsIntro,
        T::BenchIntro,
        T::BenchTaken,
        T::BenchGroup,
        T::Retry,
        T::Replay,
        T::RescueUndo,
        T::RescueSlot,
        T::RescueMagnet,
        T::InReserve,
        T::NoRescue,
        T::NoBooster,
        T::BonusNew,
        T::BonusUndoDesc,
        T::BonusSlotDesc,
        T::BonusMagnetDesc,
        T::BonusGift,
        T::GotIt,
        T::BonusUnlocked,
        T::BoosterLocked,
        T::Star2Rule,
        T::Star3Rule,
        T::Star3RuleOne,
        T::StarsHint,
        T::ExpertNeedStars,
        T::Shop,
        T::TabCars,
        T::TabLot,
        T::TabCrowd,
        T::TabWin,
        T::TabBonus,
        T::Equipped,
        T::Equip,
        T::AfterWins,
        T::Buy,
        T::NotEnoughStars,
        T::ReserveFull,
        T::FeatVeryHard,
        T::FeatHard10,
        T::FeatChapter2,
        T::FeatExpert,
        T::ReserveStar,
        T::ResumeThere,
        T::Tuto1,
        T::Tuto1b,
        T::Tuto2,
        T::Tuto3,
        T::Tutorial,
        T::HintGarage,
        T::HintLocked,
        T::HintLong,
        T::HintHelp,
        T::HintFirst,
        T::HintGoal,
        T::HintSit,
    ];
}

/// Remplace les `{}` successifs par les arguments.
pub fn fill(pattern: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut rest = pattern;
    let mut i = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        out.push_str(args.get(i).copied().unwrap_or(""));
        i += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

pub fn tr(lang: Lang, t: T) -> &'static str {
    use Lang::*;
    use T::*;
    match (t, lang) {
        (Tagline, Fr) => "Sors les voitures, embarque la foule.",
        (Tagline, En) => "Get the cars out, board the crowd.",
        (Tagline, It) => "Fai uscire le auto, fai salire la folla.",
        (Tagline, Es) => "Saca los coches, sube a la gente.",
        (Tagline, Va) => "Trau els cotxes, fes pujar la gent.",
        (Tagline, Ga) => "Tabhair na carranna amach, cuir an slua isteach.",

        (Play, Fr) => "Jouer",
        (Play, En) => "Play",
        (Play, It) => "Gioca",
        (Play, Es) => "Jugar",
        (Play, Va) => "Jugar",
        (Play, Ga) => "Imir",

        (Endless, Fr) => "Mode infini",
        (Endless, En) => "Endless mode",
        (Endless, It) => "Modalità infinita",
        (Endless, Es) => "Modo infinito",
        (Endless, Va) => "Mode infinit",
        (Endless, Ga) => "Mód gan teorainn",

        (Levels, Fr) => "Niveaux",
        (Levels, En) => "Levels",
        (Levels, It) => "Livelli",
        (Levels, Es) => "Niveles",
        (Levels, Va) => "Nivells",
        (Levels, Ga) => "Leibhéil",

        (Back, Fr) => "Retour",
        (Back, En) => "Back",
        (Back, It) => "Indietro",
        (Back, Es) => "Volver",
        (Back, Va) => "Tornar",
        (Back, Ga) => "Siar",

        (Sound, Fr) => "Son",
        (Sound, En) => "Sound",
        (Sound, It) => "Suono",
        (Sound, Es) => "Sonido",
        (Sound, Va) => "So",
        (Sound, Ga) => "Fuaim",
        (Music, Fr) => "Musique",
        (Music, En) => "Music",
        (Music, It) => "Musica",
        (Music, Es) => "Música",
        (Music, Va) => "Música",
        (Music, Ga) => "Ceol",

        (Shapes, Fr) => "Formes",
        (Shapes, En) => "Shapes",
        (Shapes, It) => "Forme",
        (Shapes, Es) => "Formas",
        (Shapes, Va) => "Formes",
        (Shapes, Ga) => "Cruthanna",

        (Fast, Fr) => "Rapide",
        (Fast, En) => "Fast",
        (Fast, It) => "Veloce",
        (Fast, Es) => "Rápido",
        (Fast, Va) => "Ràpid",
        (Fast, Ga) => "Tapa",

        (Vibrations, Fr) => "Vibrations",
        (Vibrations, En) => "Vibration",
        (Vibrations, It) => "Vibrazione",
        (Vibrations, Es) => "Vibración",
        (Vibrations, Va) => "Vibració",
        (Vibrations, Ga) => "Crith",

        (Language, Fr) => "Langue",
        (Language, En) => "Language",
        (Language, It) => "Lingua",
        (Language, Es) => "Idioma",
        (Language, Va) => "Llengua",
        (Language, Ga) => "Teanga",

        (Difficulty, Fr) => "Difficulté",
        (Difficulty, En) => "Difficulty",
        (Difficulty, It) => "Difficoltà",
        (Difficulty, Es) => "Dificultad",
        (Difficulty, Va) => "Dificultat",
        (Difficulty, Ga) => "Deacracht",

        (Easy, Fr) => "Facile",
        (Easy, En) => "Easy",
        (Easy, It) => "Facile",
        (Easy, Es) => "Fácil",
        (Easy, Va) => "Fàcil",
        (Easy, Ga) => "Éasca",

        (Normal, Fr) => "Normal",
        (Normal, En) => "Normal",
        (Normal, It) => "Normale",
        (Normal, Es) => "Normal",
        (Normal, Va) => "Normal",
        (Normal, Ga) => "Normálta",

        (Hard, Fr) => "Difficile",
        (Hard, En) => "Hard",
        (Hard, It) => "Difficile",
        (Hard, Es) => "Difícil",
        (Hard, Va) => "Difícil",
        (Hard, Ga) => "Deacair",

        (Expert, Fr) => "Expert",
        (Expert, En) => "Expert",
        (Expert, It) => "Esperto",
        (Expert, Es) => "Experto",
        (Expert, Va) => "Expert",
        (Expert, Ga) => "Saineolaí",

        (LevelN, Fr) => "Niveau {}",
        (LevelN, En) => "Level {}",
        (LevelN, It) => "Livello {}",
        (LevelN, Es) => "Nivel {}",
        (LevelN, Va) => "Nivell {}",
        (LevelN, Ga) => "Leibhéal {}",

        (Chapter3Locked, Fr) => "Finis le niveau 60, ou gagne {} étoiles dans le chapitre 2 (tu en as {}).",
        (Chapter3Locked, En) => "Finish level 60, or earn {} stars in chapter 2 (you have {}).",
        (Chapter3Locked, It) => "Finisci il livello 60, o guadagna {} stelle nel capitolo 2 (ne hai {}).",
        (Chapter3Locked, Es) => "Termina el nivel 60, o consigue {} estrellas en el capítulo 2 (tienes {}).",
        (Chapter3Locked, Va) => "Acaba el nivell 60, o aconseguix {} estreles en el capítol 2 (en tens {}).",
        (Chapter3Locked, Ga) => "Críochnaigh leibhéal 60, nó tuill {} réalta i gcaibidil 2 (tá {} agat).",

        (BenchIntro, Fr) => "Nouveau : le banc ! Touche la personne en tête de file pour l'asseoir. La file avance, et elle montera la première dès qu'un véhicule de sa couleur sera garé.",
        (BenchIntro, En) => "New: the bench! Tap the person at the front of the queue to sit them down. The queue moves on, and they board first as soon as a vehicle of their colour is parked.",
        (BenchIntro, It) => "Novità: la panchina! Tocca la persona in testa alla fila per farla sedere. La fila avanza, e lei salirà per prima appena un veicolo del suo colore sarà parcheggiato.",
        (BenchIntro, Es) => "Novedad: ¡el banco! Toca a la persona que encabeza la cola para sentarla. La cola avanza, y subirá la primera en cuanto haya aparcado un vehículo de su color.",
        (BenchIntro, Va) => "Novetat: el banc! Toca la persona que encapçala la cua per a asseure-la. La cua avança, i pujarà la primera tan prompte com hi haja aparcat un vehicle del seu color.",
        (BenchIntro, Ga) => "Nua: an binse! Tapáil an duine ag tosach na scuaine chun suí síos. Bogann an scuaine ar aghaidh, agus rachaidh sé isteach ar dtús chomh luath is a pháirceálfar feithicil dá dhath.",

        (BenchTaken, Fr) => "Le banc est pris.",
        (BenchTaken, En) => "The bench is taken.",
        (BenchTaken, It) => "La panchina è occupata.",
        (BenchTaken, Es) => "El banco está ocupado.",
        (BenchTaken, Va) => "El banc està ocupat.",
        (BenchTaken, Ga) => "Tá an binse tógtha.",

        (BenchGroup, Fr) => "Un groupe ne tient pas sur le banc.",
        (BenchGroup, En) => "A group doesn't fit on the bench.",
        (BenchGroup, It) => "Un gruppo non entra sulla panchina.",
        (BenchGroup, Es) => "Un grupo no cabe en el banco.",
        (BenchGroup, Va) => "Un grup no cap al banc.",
        (BenchGroup, Ga) => "Ní luíonn grúpa ar an mbinse.",

        (HintSit, Fr) => "Coup de pouce : commence par asseoir la personne de tête sur le banc.",
        (HintSit, En) => "A little help: start by sitting the person at the front on the bench.",
        (HintSit, It) => "Un aiutino: comincia facendo sedere sulla panchina la persona in testa.",
        (HintSit, Es) => "Una ayudita: empieza por sentar en el banco a la persona de delante.",
        (HintSit, Va) => "Una ajudeta: comença per asseure al banc la persona del davant.",
        (HintSit, Ga) => "Cúnamh beag: tosaigh trí shuí an duine chun tosaigh ar an mbinse.",

        (ChapterN, Fr) => "Chapitre {}",
        (ChapterN, En) => "Chapter {}",
        (ChapterN, It) => "Capitolo {}",
        (ChapterN, Es) => "Capítulo {}",
        (ChapterN, Va) => "Capítol {}",
        (ChapterN, Ga) => "Caibidil {}",

        (Chapter2Locked, Fr) => "Finis le niveau 40, ou gagne {} étoiles dans le chapitre 1 (tu en as {}).",
        (Chapter2Locked, En) => "Finish level 40, or earn {} stars in chapter 1 (you have {}).",
        (Chapter2Locked, It) => "Finisci il livello 40, o guadagna {} stelle nel capitolo 1 (ne hai {}).",
        (Chapter2Locked, Es) => "Termina el nivel 40, o consigue {} estrellas en el capítulo 1 (tienes {}).",
        (Chapter2Locked, Va) => "Acaba el nivell 40, o aconseguix {} estreles en el capítol 1 (en tens {}).",
        (Chapter2Locked, Ga) => "Críochnaigh leibhéal 40, nó tuill {} réalta i gcaibidil 1 (tá {} agat).",

        (EndlessN, Fr) => "Infini · {}",
        (EndlessN, En) => "Endless · {}",
        (EndlessN, It) => "Infinito · {}",
        (EndlessN, Es) => "Infinito · {}",
        (EndlessN, Va) => "Infinit · {}",
        (EndlessN, Ga) => "Gan teorainn · {}",

        (CampaignDone, Fr) => "Campagne terminée !",
        (CampaignDone, En) => "Campaign complete!",
        (CampaignDone, It) => "Campagna completata!",
        (CampaignDone, Es) => "¡Campaña completada!",
        (CampaignDone, Va) => "Campanya completada!",
        (CampaignDone, Ga) => "Feachtas críochnaithe!",

        (TierHard, Fr) => "Corsé",
        (TierHard, En) => "Tricky",
        (TierHard, It) => "Impegnativo",
        (TierHard, Es) => "Complicado",
        (TierHard, Va) => "Complicat",
        (TierHard, Ga) => "Dúshlánach",

        (TierVeryHard, Fr) => "Très corsé",
        (TierVeryHard, En) => "Very tricky",
        (TierVeryHard, It) => "Molto impegnativo",
        (TierVeryHard, Es) => "Muy complicado",
        (TierVeryHard, Va) => "Molt complicat",
        (TierVeryHard, Ga) => "An-dúshlánach",

        (Undo, Fr) => "Annuler",
        (Undo, En) => "Undo",
        (Undo, It) => "Annulla",
        (Undo, Es) => "Deshacer",
        (Undo, Va) => "Desfer",
        (Undo, Ga) => "Cealaigh",

        (PlusSlot, Fr) => "+ Place",
        (PlusSlot, En) => "+ Space",
        (PlusSlot, It) => "+ Posto",
        (PlusSlot, Es) => "+ Plaza",
        (PlusSlot, Va) => "+ Plaça",
        (PlusSlot, Ga) => "+ Spás",

        (Magnet, Fr) => "Aimant",
        (Magnet, En) => "Magnet",
        (Magnet, It) => "Calamita",
        (Magnet, Es) => "Imán",
        (Magnet, Va) => "Imant",
        (Magnet, Ga) => "Maighnéad",

        (Last, Fr) => "Dernière",
        (Last, En) => "Last one",
        (Last, It) => "Ultimo",
        (Last, Es) => "Última",
        (Last, Va) => "Última",
        (Last, Ga) => "Ceann deireanach",

        (Bravo, Fr) => "Bravo !",
        (Bravo, En) => "Well done!",
        (Bravo, It) => "Ottimo!",
        (Bravo, Es) => "¡Bravo!",
        (Bravo, Va) => "Molt bé!",
        (Bravo, Ga) => "Maith thú!",

        (Next, Fr) => "Suivant",
        (Next, En) => "Next",
        (Next, It) => "Avanti",
        (Next, Es) => "Siguiente",
        (Next, Va) => "Següent",
        (Next, Ga) => "Ar aghaidh",

        (Menu, Fr) => "Menu",
        (Menu, En) => "Menu",
        (Menu, It) => "Menu",
        (Menu, Es) => "Menú",
        (Menu, Va) => "Menú",
        (Menu, Ga) => "Roghchlár",

        (BonusWon, Fr) => "Bonus gagné : +1 {}",
        (BonusWon, En) => "Bonus earned: +1 {}",
        (BonusWon, It) => "Bonus vinto: +1 {}",
        (BonusWon, Es) => "Bonus ganado: +1 {}",
        (BonusWon, Va) => "Bonus guanyat: +1 {}",
        (BonusWon, Ga) => "Bónas buaite: +1 {}",

        (Jam, Fr) => "Bouchon !",
        (Jam, En) => "Gridlock!",
        (Jam, It) => "Ingorgo!",
        (Jam, Es) => "¡Atasco!",
        (Jam, Va) => "Embotellament!",
        (Jam, Ga) => "Brú tráchta!",

        (LoseReason, Fr) => "Plus de place, et personne ne peut monter.",
        (LoseReason, En) => "No space left, and nobody can get on.",
        (LoseReason, It) => "Nessun posto libero e nessuno può salire.",
        (LoseReason, Es) => "No queda sitio y nadie puede subir.",
        (LoseReason, Va) => "No queda lloc i ningú pot pujar.",
        (LoseReason, Ga) => "Níl aon spás fágtha agus ní féidir le héinne dul isteach.",

        (GroupsIntro, Fr) => "Les groupes montent ensemble : il leur faut un véhicule avec assez de places libres pour tout le groupe.",
        (GroupsIntro, En) => "Groups board together: they need a vehicle with enough free seats for the whole group.",
        (GroupsIntro, It) => "I gruppi salgono insieme: serve un veicolo con abbastanza posti liberi per tutto il gruppo.",
        (GroupsIntro, Es) => "Los grupos suben juntos: necesitan un vehículo con sitio libre para todo el grupo.",
        (GroupsIntro, Va) => "Els grups pugen junts: necessiten un vehicle amb prou seients lliures per a tot el grup.",
        (GroupsIntro, Ga) => "Téann grúpaí isteach le chéile: teastaíonn feithicil uathu a bhfuil dóthain suíochán saor inti don ghrúpa ar fad.",

        (BarriersIntro, Fr) => "Une barrière se lève quand assez de véhicules de sa couleur sont partis pleins (le chiffre).",
        (BarriersIntro, En) => "A barrier lifts once enough vehicles of its colour have left full (the number).",
        (BarriersIntro, It) => "Una sbarra si alza quando abbastanza veicoli del suo colore sono partiti pieni (il numero).",
        (BarriersIntro, Es) => "Una barrera se levanta cuando han salido llenos bastantes vehículos de su color (el número).",
        (BarriersIntro, Va) => "Una barrera s'alça quan han eixit plens prou vehicles del seu color (el número).",
        (BarriersIntro, Ga) => "Ardaítear bacainn nuair a bhíonn dóthain feithiclí dá dath imithe agus iad lán (an uimhir).",

        (LoseLostSeat, Fr) => "Siège perdu : ce véhicule ne pourra plus jamais se remplir.",
        (LoseLostSeat, En) => "Lost seat: this vehicle can never be filled now.",
        (LoseLostSeat, It) => "Posto perso: questo veicolo non potrà più riempirsi.",
        (LoseLostSeat, Es) => "Asiento perdido: este vehículo ya no podrá llenarse.",
        (LoseLostSeat, Va) => "Seient perdut: este vehicle ja no es podrà omplir.",
        (LoseLostSeat, Ga) => "Suíochán caillte: ní féidir an fheithicil seo a líonadh anois.",

        (LoseNoMove, Fr) => "Plus aucun coup : les voies restantes sont barrées et personne ne peut monter.",
        (LoseNoMove, En) => "No move left: the remaining lanes are barred and nobody can board.",
        (LoseNoMove, It) => "Nessuna mossa: le corsie rimaste sono sbarrate e nessuno può salire.",
        (LoseNoMove, Es) => "No quedan movimientos: los carriles restantes están cortados y nadie puede subir.",
        (LoseNoMove, Va) => "No queden moviments: els carrils que queden estan tallats i ningú no pot pujar.",
        (LoseNoMove, Ga) => "Níl beart ar bith fágtha: tá na lánaí eile faoi bhac agus ní féidir le duine ar bith dul isteach.",

        (Retry, Fr) => "Recommencer",
        (Retry, En) => "Try again",
        (Retry, It) => "Riprova",
        (Retry, Es) => "Reintentar",
        (Retry, Va) => "Reintentar",
        (Retry, Ga) => "Bain triail eile as",

        (Replay, Fr) => "Rejouer",
        (Replay, En) => "Replay",
        (Replay, It) => "Rigioca",
        (Replay, Es) => "Repetir",
        (Replay, Va) => "Repetir",
        (Replay, Ga) => "Athimirt",

        (RescueUndo, Fr) => "Annuler le dernier coup",
        (RescueUndo, En) => "Undo the last move",
        (RescueUndo, It) => "Annulla l'ultima mossa",
        (RescueUndo, Es) => "Deshacer el último movimiento",
        (RescueUndo, Va) => "Desfer l'últim moviment",
        (RescueUndo, Ga) => "Cealaigh an beart deireanach",

        (RescueSlot, Fr) => "Ouvrir une place",
        (RescueSlot, En) => "Open a space",
        (RescueSlot, It) => "Sblocca un posto",
        (RescueSlot, Es) => "Desbloquear una plaza",
        (RescueSlot, Va) => "Desbloquejar una plaça",
        (RescueSlot, Ga) => "Oscail spás",

        (RescueMagnet, Fr) => "Aimant : faire passer devant",
        (RescueMagnet, En) => "Magnet: call them forward",
        (RescueMagnet, It) => "Calamita: falli passare avanti",
        (RescueMagnet, Es) => "Imán: que pasen delante",
        (RescueMagnet, Va) => "Imant: que passen al davant",
        (RescueMagnet, Ga) => "Maighnéad: tabhair chun tosaigh iad",

        (InReserve, Fr) => "(bonus : {} en réserve)",
        (InReserve, En) => "(bonus: {} left)",
        (InReserve, It) => "(bonus: {} di scorta)",
        (InReserve, Es) => "(bonus disponibles: {})",
        (InReserve, Va) => "(bonus disponibles: {})",
        (InReserve, Ga) => "(bónas: {} fágtha)",

        (NoRescue, Fr) => "Pas de bonus utile en réserve.",
        (NoRescue, En) => "No useful bonus left.",
        (NoRescue, It) => "Nessun bonus utile rimasto.",
        (NoRescue, Es) => "No queda ningún bonus útil.",
        (NoRescue, Va) => "No queda cap bonus útil.",
        (NoRescue, Ga) => "Níl bónas úsáideach ar bith fágtha.",

        (NoBooster, Fr) => "Plus de bonus de ce type : gagne des niveaux pour en récupérer.",
        (NoBooster, En) => "No bonus of this kind left: win levels to earn more.",
        (NoBooster, It) => "Non hai più bonus di questo tipo: vinci livelli per ottenerne altri.",
        (NoBooster, Es) => "No te quedan bonus de este tipo: gana niveles para conseguir más.",
        (NoBooster, Va) => "No et queden bonus d'este tipus: guanya nivells per a obtindre'n més.",
        (NoBooster, Ga) => "Níl a thuilleadh bónas den chineál seo agat: buaigh leibhéil chun tuilleadh a fháil.",

        (BonusNew, Fr) => "Nouveau bonus !",
        (BonusNew, En) => "New bonus!",
        (BonusNew, It) => "Nuovo bonus!",
        (BonusNew, Es) => "¡Nuevo bonus!",
        (BonusNew, Va) => "Nou bonus!",
        (BonusNew, Ga) => "Bónas nua!",

        (BonusUndoDesc, Fr) => "Annule ton dernier coup : le véhicule revient dans le parking, et la file comme avant.",
        (BonusUndoDesc, En) => "Undoes your last move: the vehicle goes back to the car park, and the queue as it was.",
        (BonusUndoDesc, It) => "Annulla l'ultima mossa: il veicolo torna nel parcheggio e la fila com'era prima.",
        (BonusUndoDesc, Es) => "Deshace tu último movimiento: el vehículo vuelve al aparcamiento y la fila queda como antes.",
        (BonusUndoDesc, Va) => "Desfà el teu últim moviment: el vehicle torna a l'aparcament i la fila queda com abans.",
        (BonusUndoDesc, Ga) => "Cealaíonn sé do bheart deireanach: filleann an fheithicil ar an gcarrchlós, agus an scuaine mar a bhí.",

        (BonusSlotDesc, Fr) => "Ouvre une place cadenassée jusqu'à la fin du niveau.",
        (BonusSlotDesc, En) => "Opens a locked space until the end of the level.",
        (BonusSlotDesc, It) => "Sblocca un posto con lucchetto fino alla fine del livello.",
        (BonusSlotDesc, Es) => "Desbloquea una plaza con candado hasta el final del nivel.",
        (BonusSlotDesc, Va) => "Desbloqueja una plaça amb cadenat fins al final del nivell.",
        (BonusSlotDesc, Ga) => "Osclaíonn sé spás faoi ghlas go dtí deireadh an leibhéil.",

        (BonusMagnetDesc, Fr) => "Fait passer en tête de file les personnes qui peuvent monter dans les véhicules garés.",
        (BonusMagnetDesc, En) => "Brings to the front of the queue the people who can board the parked vehicles.",
        (BonusMagnetDesc, It) => "Porta in testa alla fila le persone che possono salire sui veicoli parcheggiati.",
        (BonusMagnetDesc, Es) => "Pone al principio de la fila a las personas que pueden subir a los vehículos aparcados.",
        (BonusMagnetDesc, Va) => "Posa al principi de la fila les persones que poden pujar als vehicles aparcats.",
        (BonusMagnetDesc, Ga) => "Tugann sé chun tosaigh sa scuaine na daoine atá in ann dul isteach sna feithiclí páirceáilte.",

        (BonusGift, Fr) => "En voici 2 pour commencer. Ensuite, chaque victoire rapporte un bonus.",
        (BonusGift, En) => "Here are 2 to start with. After that, every win earns a bonus.",
        (BonusGift, It) => "Eccone 2 per cominciare. Poi ogni vittoria fa guadagnare un bonus.",
        (BonusGift, Es) => "Aquí tienes 2 para empezar. Después, cada victoria te da un bonus.",
        (BonusGift, Va) => "Ací en tens 2 per a començar. Després, cada victòria et dona un bonus.",
        (BonusGift, Ga) => "Seo 2 duit le tosú. Ina dhiaidh sin, tuilleann gach bua bónas.",

        (GotIt, Fr) => "Compris !",
        (GotIt, En) => "Got it!",
        (GotIt, It) => "Capito!",
        (GotIt, Es) => "¡Entendido!",
        (GotIt, Va) => "Entés!",
        (GotIt, Ga) => "Tuigim!",

        (BonusUnlocked, Fr) => "Nouveau bonus : {} !",
        (BonusUnlocked, En) => "New bonus: {}!",
        (BonusUnlocked, It) => "Nuovo bonus: {}!",
        (BonusUnlocked, Es) => "¡Nuevo bonus: {}!",
        (BonusUnlocked, Va) => "Nou bonus: {}!",
        (BonusUnlocked, Ga) => "Bónas nua: {}!",

        (BoosterLocked, Fr) => "Ce bonus se débloque après {} victoires.",
        (BoosterLocked, En) => "This bonus unlocks after {} wins.",
        (BoosterLocked, It) => "Questo bonus si sblocca dopo {} vittorie.",
        (BoosterLocked, Es) => "Este bonus se desbloquea tras {} victorias.",
        (BoosterLocked, Va) => "Este bonus es desbloqueja després de {} victòries.",
        (BoosterLocked, Ga) => "Díghlasálfar an bónas seo tar éis {} bua.",

        (Star2Rule, Fr) => "Sans + Place ni Aimant",
        (Star2Rule, En) => "No + Space or Magnet",
        (Star2Rule, It) => "Senza + Posto né Calamita",
        (Star2Rule, Es) => "Sin + Plaza ni Imán",
        (Star2Rule, Va) => "Sense + Plaça ni Imant",
        (Star2Rule, Ga) => "Gan + Spás ná Maighnéad",

        (Star3Rule, Fr) => "Sans annuler, {} places au plus",
        (Star3Rule, En) => "No undo, at most {} spaces",
        (Star3Rule, It) => "Senza annullare, al massimo {} posti",
        (Star3Rule, Es) => "Sin deshacer, como mucho {} plazas",
        (Star3Rule, Va) => "Sense desfer, com a molt {} places",
        (Star3Rule, Ga) => "Gan cealú, {} spás ar a mhéad",

        (Star3RuleOne, Fr) => "Sans annuler, une seule place à la fois",
        (Star3RuleOne, En) => "No undo, one space at a time",
        (Star3RuleOne, It) => "Senza annullare, un posto alla volta",
        (Star3RuleOne, Es) => "Sin deshacer, una plaza a la vez",
        (Star3RuleOne, Va) => "Sense desfer, una plaça alhora",
        (Star3RuleOne, Ga) => "Gan cealú, spás amháin ag an am",

        (StarsHint, Fr) => "Étoiles : la 2e sans + Place ni Aimant ; la 3e sans annuler et sans dépasser la barre dorée.",
        (StarsHint, En) => "Stars: the 2nd without + Space or Magnet; the 3rd without undoing and within the gold bar.",
        (StarsHint, It) => "Stelle: la seconda senza + Posto né Calamita; la terza senza annullare e senza superare la barra dorata.",
        (StarsHint, Es) => "Estrellas: la segunda sin + Plaza ni Imán; la tercera sin deshacer y sin pasar la barra dorada.",
        (StarsHint, Va) => "Estreles: la segona sense + Plaça ni Imant; la tercera sense desfer i sense passar la barra daurada.",
        (StarsHint, Ga) => "Réaltaí: an dara ceann gan + Spás ná Maighnéad; an tríú ceann gan cealú agus taobh istigh den bharra órga.",

        (ExpertNeedStars, Fr) => "Gagne {} étoiles pour ouvrir le mode Expert.",
        (ExpertNeedStars, En) => "Earn {} stars to open Expert mode.",
        (ExpertNeedStars, It) => "Guadagna {} stelle per aprire la modalità Esperto.",
        (ExpertNeedStars, Es) => "Consigue {} estrellas para abrir el modo Experto.",
        (ExpertNeedStars, Va) => "Aconseguix {} estreles per a obrir el mode Expert.",
        (ExpertNeedStars, Ga) => "Tuill {} réalta chun an mód Saineolaí a oscailt.",

        (Shop, Fr) => "Boutique",
        (Shop, En) => "Shop",
        (Shop, It) => "Negozio",
        (Shop, Es) => "Tienda",
        (Shop, Va) => "Botiga",
        (Shop, Ga) => "Siopa",

        (TabCars, Fr) => "Voitures",
        (TabCars, En) => "Cars",
        (TabCars, It) => "Auto",
        (TabCars, Es) => "Coches",
        (TabCars, Va) => "Cotxes",
        (TabCars, Ga) => "Carranna",

        (TabLot, Fr) => "Parking",
        (TabLot, En) => "Car park",
        (TabLot, It) => "Parcheggio",
        (TabLot, Es) => "Aparcamiento",
        (TabLot, Va) => "Aparcament",
        (TabLot, Ga) => "Carrchlós",

        (TabCrowd, Fr) => "Foule",
        (TabCrowd, En) => "Crowd",
        (TabCrowd, It) => "Folla",
        (TabCrowd, Es) => "Multitud",
        (TabCrowd, Va) => "Multitud",
        (TabCrowd, Ga) => "Slua",

        (TabWin, Fr) => "Victoire",
        (TabWin, En) => "Victory",
        (TabWin, It) => "Vittoria",
        (TabWin, Es) => "Victoria",
        (TabWin, Va) => "Victòria",
        (TabWin, Ga) => "Bua",

        (TabBonus, Fr) => "Bonus",
        (TabBonus, En) => "Bonuses",
        (TabBonus, It) => "Bonus",
        (TabBonus, Es) => "Bonus",
        (TabBonus, Va) => "Bonus",
        (TabBonus, Ga) => "Bónais",

        (Equipped, Fr) => "Choisi",
        (Equipped, En) => "Equipped",
        (Equipped, It) => "In uso",
        (Equipped, Es) => "En uso",
        (Equipped, Va) => "En ús",
        (Equipped, Ga) => "In úsáid",

        (Equip, Fr) => "Choisir",
        (Equip, En) => "Equip",
        (Equip, It) => "Usa",
        (Equip, Es) => "Usar",
        (Equip, Va) => "Usar",
        (Equip, Ga) => "Úsáid",

        (AfterWins, Fr) => "Après {} victoires",
        (AfterWins, En) => "After {} wins",
        (AfterWins, It) => "Dopo {} vittorie",
        (AfterWins, Es) => "Tras {} victorias",
        (AfterWins, Va) => "Després de {} victòries",
        (AfterWins, Ga) => "Tar éis {} bua",

        (Buy, Fr) => "Acheter",
        (Buy, En) => "Buy",
        (Buy, It) => "Compra",
        (Buy, Es) => "Comprar",
        (Buy, Va) => "Comprar",
        (Buy, Ga) => "Ceannaigh",

        (NotEnoughStars, Fr) => "Il te manque {} étoiles.",
        (NotEnoughStars, En) => "You need {} more stars.",
        (NotEnoughStars, It) => "Ti mancano {} stelle.",
        (NotEnoughStars, Es) => "Te faltan {} estrellas.",
        (NotEnoughStars, Va) => "Et falten {} estreles.",
        (NotEnoughStars, Ga) => "Teastaíonn {} réalta eile uait.",

        (ReserveFull, Fr) => "Réserve pleine",
        (ReserveFull, En) => "Reserve full",
        (ReserveFull, It) => "Scorta piena",
        (ReserveFull, Es) => "Reserva llena",
        (ReserveFull, Va) => "Reserva plena",
        (ReserveFull, Ga) => "Stór lán",

        (FeatExpert, Fr) => "Un niveau Expert à 3 étoiles",
        (FeatExpert, En) => "An Expert level with 3 stars",
        (FeatExpert, It) => "Un livello Esperto a 3 stelle",
        (FeatExpert, Es) => "Un nivel Experto con 3 estrellas",
        (FeatExpert, Va) => "Un nivell Expert amb 3 estreles",
        (FeatExpert, Ga) => "Leibhéal Saineolaí le 3 réalta",

        (FeatChapter2, Fr) => "Finir un chapitre 2",
        (FeatChapter2, En) => "Finish a chapter 2",
        (FeatChapter2, It) => "Finire un capitolo 2",
        (FeatChapter2, Es) => "Terminar un capítulo 2",
        (FeatChapter2, Va) => "Acabar un capítol 2",
        (FeatChapter2, Ga) => "Caibidil 2 a chríochnú",

        (FeatHard10, Fr) => "10 niveaux Difficile à 3 étoiles",
        (FeatHard10, En) => "10 Hard levels with 3 stars",
        (FeatHard10, It) => "10 livelli Difficile a 3 stelle",
        (FeatHard10, Es) => "10 niveles Difícil con 3 estrellas",
        (FeatHard10, Va) => "10 nivells Difícil amb 3 estreles",
        (FeatHard10, Ga) => "10 leibhéal Deacair le 3 réalta",

        (FeatVeryHard, Fr) => "Un niveau très difficile à 3 étoiles",
        (FeatVeryHard, En) => "A very hard level with 3 stars",
        (FeatVeryHard, It) => "Un livello molto difficile a 3 stelle",
        (FeatVeryHard, Es) => "Un nivel muy difícil con 3 estrellas",
        (FeatVeryHard, Va) => "Un nivell molt difícil amb 3 estreles",
        (FeatVeryHard, Ga) => "Leibhéal an-deacair le 3 réalta",

        (ReserveStar, Fr) => "Réserve de bonus pleine : +1 étoile",
        (ReserveStar, En) => "Bonus reserve full: +1 star",
        (ReserveStar, It) => "Scorta di bonus piena: +1 stella",
        (ReserveStar, Es) => "Reserva de bonus llena: +1 estrella",
        (ReserveStar, Va) => "Reserva de bonus plena: +1 estrela",
        (ReserveStar, Ga) => "Stór bónas lán: +1 réalta",

        (ResumeThere, Fr) => "Reprendre là",
        (ResumeThere, En) => "Resume there",
        (ResumeThere, It) => "Riprendi lì",
        (ResumeThere, Es) => "Seguir desde ahí",
        (ResumeThere, Va) => "Reprén ací",
        (ResumeThere, Ga) => "Lean ar aghaidh ansin",

        (Tuto1, Fr) => "Touche une voiture : elle file tout droit, dans le sens de sa flèche.",
        (Tuto1, En) => "Tap a car: it drives straight ahead, the way its arrow points.",
        (Tuto1, It) => "Tocca un'auto: va dritta, nella direzione della sua freccia.",
        (Tuto1, Es) => "Toca un coche: avanza recto, en el sentido de su flecha.",
        (Tuto1, Va) => "Toca un cotxe: va tot recte, en el sentit de la seua fletxa.",
        (Tuto1, Ga) => "Tapáil carr: téann sé díreach ar aghaidh, sa treo a thaispeánann a shaighead.",

        (Tuto1b, Fr) => "Garée ! Les passagers de sa couleur montent. Pleine, elle s'en va.",
        (Tuto1b, En) => "Parked! Passengers of its colour get in. Once full, it drives off.",
        (Tuto1b, It) => "Parcheggiata! Salgono i passeggeri del suo colore. Quando è piena, se ne va.",
        (Tuto1b, Es) => "¡Aparcado! Suben los pasajeros de su color. Cuando se llena, se va.",
        (Tuto1b, Va) => "Aparcat! Pugen els passatgers del seu color. Quan està ple, se'n va.",
        (Tuto1b, Ga) => "Páirceáilte! Téann na paisinéirí den dath céanna isteach. Nuair a bhíonn sé lán, imíonn sé.",

        (Tuto2, Fr) => "Une voiture bloquée cogne et revient : libère d'abord sa voie.",
        (Tuto2, En) => "A blocked car bumps and comes back: clear its lane first.",
        (Tuto2, It) => "Un'auto bloccata sbatte e torna indietro: prima libera la sua corsia.",
        (Tuto2, Es) => "Un coche bloqueado choca y vuelve: primero despeja su carril.",
        (Tuto2, Va) => "Un cotxe bloquejat xoca i torna: primer allibera el seu carril.",
        (Tuto2, Ga) => "Buaileann carr sáinnithe faoi bhac agus tagann sé ar ais: glan a lána ar dtús.",
        (Tuto3, Fr) => "Sa couleur n'attend pas encore ? Gare-la sur une place d'attente. Toutes prises : c'est le bouchon !",
        (Tuto3, En) => "Its colour isn't waiting yet? Park it in a waiting space. All spaces full: traffic jam!",
        (Tuto3, It) => "Il suo colore non è ancora in fila? Parcheggiala in un posto d'attesa. Tutti occupati: è l'ingorgo!",
        (Tuto3, Es) => "¿Su color aún no espera? Apárcalo en una plaza de espera. Todas ocupadas: ¡atasco!",
        (Tuto3, Va) => "El seu color encara no espera? Aparca'l en una plaça d'espera. Totes ocupades: embús!",
        (Tuto3, Ga) => "Níl a dhath ag fanacht fós? Páirceáil é i spás feithimh. Gach spás lán: brú tráchta!",
        (Tutorial, Fr) => "Tutoriel",
        (Tutorial, En) => "Tutorial",
        (Tutorial, It) => "Tutorial",
        (Tutorial, Es) => "Tutorial",
        (Tutorial, Va) => "Tutorial",
        (Tutorial, Ga) => "Treoir",

        (HintGarage, Fr) => "Le garage fait sortir ses voitures une par une, quand la case devant lui est libre.",
        (HintGarage, En) => "The garage lets its cars out one by one, whenever the square in front of it is free.",
        (HintGarage, It) => "Il garage fa uscire le sue auto una alla volta, quando la casella davanti è libera.",
        (HintGarage, Es) => "El garaje saca sus coches de uno en uno, cuando la casilla de delante está libre.",
        (HintGarage, Va) => "El garatge trau els seus cotxes d'un en un, quan la casella de davant està lliure.",
        (HintGarage, Ga) => "Ligeann an garáiste a chuid carranna amach ceann ar cheann, nuair a bhíonn an chearnóg os a chomhair saor.",

        (HintLocked, Fr) => "Places cadenassées : le bonus « + Place » en ouvre une. Garde-le pour les coups durs !",
        (HintLocked, En) => "Locked spaces: the “+ Space” bonus opens one. Save it for tough moments!",
        (HintLocked, It) => "Posti con lucchetto: il bonus «+ Posto» ne sblocca uno. Tienilo per i momenti difficili!",
        (HintLocked, Es) => "Plazas con candado: el bonus «+ Plaza» desbloquea una. ¡Guárdalo para los momentos difíciles!",
        (HintLocked, Va) => "Places amb cadenat: el bonus «+ Plaça» en desbloqueja una. Guarda'l per als moments difícils!",
        (HintLocked, Ga) => "Spásanna faoi ghlas: osclaíonn an bónas “+ Spás” ceann acu. Coinnigh é le haghaidh na n-amanna crua!",

        (HintLong, Fr) => "Camionnettes et bus prennent plus de place… et plus de passagers (6 et 10).",
        (HintLong, En) => "Vans and buses take up more room… and more passengers (6 and 10).",
        (HintLong, It) => "Furgoni e autobus occupano più spazio… e portano più passeggeri (6 e 10).",
        (HintLong, Es) => "Furgonetas y autobuses ocupan más sitio… y llevan más pasajeros (6 y 10).",
        (HintLong, Va) => "Furgonetes i autobusos ocupen més lloc… i porten més passatgers (6 i 10).",
        (HintLong, Ga) => "Glacann veaineanna agus busanna níos mó spáis… agus níos mó paisinéirí (6 agus 10).",

        (HintHelp, Fr) => "Coup de pouce : les voitures qui brillent montrent les 3 premiers coups.",
        (HintHelp, En) => "A little help: the glowing cars show the first 3 moves.",
        (HintHelp, It) => "Un aiutino: le auto che brillano mostrano le prime 3 mosse.",
        (HintHelp, Es) => "Una ayudita: los coches que brillan muestran los 3 primeros movimientos.",
        (HintHelp, Va) => "Una ajudeta: els cotxes que brillen mostren els 3 primers moviments.",
        (HintHelp, Ga) => "Cúnamh beag: taispeánann na carranna atá ag lonrú na chéad 3 bheart.",

        (HintGoal, Fr) => "Coup de pouce : il faudra atteindre le véhicule entouré.",
        (HintGoal, En) => "A little help: you'll need to reach the circled vehicle.",
        (HintGoal, It) => "Un aiutino: dovrai raggiungere il veicolo cerchiato.",
        (HintGoal, Es) => "Una ayudita: tendrás que llegar al vehículo marcado.",
        (HintGoal, Va) => "Una ajudeta: hauràs d'arribar al vehicle marcat.",
        (HintGoal, Ga) => "Cúnamh beag: beidh ort an fheithicil faoi chiorcal a bhaint amach.",

        (HintFirst, Fr) => "Coup de pouce : commence par le véhicule qui brille.",
        (HintFirst, En) => "A little help: start with the glowing vehicle.",
        (HintFirst, It) => "Un aiutino: comincia dal veicolo che brilla.",
        (HintFirst, Es) => "Una ayudita: empieza por el vehículo que brilla.",
        (HintFirst, Va) => "Una ajudeta: comença pel vehicle que brilla.",
        (HintFirst, Ga) => "Cúnamh beag: tosaigh leis an bhfeithicil atá ag lonrú.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_translated_and_fits_the_font() {
        let font = include_bytes!("../assets/fonts/LilitaOne-Regular.ttf");
        let face = ttf_parser::Face::parse(font, 0).expect("police");
        for lang in Lang::ALL {
            for t in T::ALL {
                let s = tr(lang, t);
                assert!(!s.is_empty(), "{lang:?} {t:?}");
                for ch in s.chars() {
                    assert!(ch == ' ' || face.glyph_index(ch).is_some(), "glyphe manquant {ch:?} ({lang:?} {t:?})");
                }
                // Même nombre d'emplacements qu'en français.
                assert_eq!(s.matches("{}").count(), tr(Lang::Fr, t).matches("{}").count(), "{lang:?} {t:?}");
            }
            for ch in lang.name().chars() {
                assert!(face.glyph_index(ch).is_some(), "glyphe manquant {ch:?} dans le nom de {lang:?}");
            }
        }
    }

    #[test]
    fn language_codes() {
        assert_eq!(Lang::from_code("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("ca-ES-valencia"), Some(Lang::Va));
        assert_eq!(Lang::from_code("es-ES"), Some(Lang::Es));
        assert_eq!(Lang::from_code("ga-IE"), Some(Lang::Ga));
        assert_eq!(Lang::from_code("en_GB.UTF-8"), Some(Lang::En));
        assert_eq!(Lang::from_code("de"), None);
        assert_eq!(fill("Niveau {} · record {}", &["3", "7"]), "Niveau 3 · record 7");
    }
}
