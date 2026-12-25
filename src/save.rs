//! Sauvegarde de la progression : localStorage sur le web, un fichier JSON ailleurs.

use bouchon::campaign::CAMPAIGN_VERSION;
use bouchon::defi::{DEFI_FIRST_TRY_STARS, DEFI_VERSION, DEFI_WINS};
use bouchon::skill::Skill;

const SKILLS: usize = Skill::COUNT;
use nanoserde::{DeJson, SerJson};

#[derive(Clone, Debug, SerJson, DeJson)]
pub struct SaveData {
    /// Difficulté choisie (0 facile, 1 normal, 2 difficile).
    pub skill: u8,
    /// Code de langue choisi (« fr », « en »…), vide tant que le joueur n'a pas choisi.
    pub lang: String,
    /// Par difficulté : plus haut niveau de campagne débloqué (index 0).
    pub unlocked: Vec<u32>,
    /// Par difficulté : niveaux de campagne réussis.
    pub done: Vec<Vec<bool>>,
    /// Par difficulté : niveau courant du mode infini (1 = premier).
    pub endless: Vec<u32>,
    /// Par difficulté : meilleur niveau atteint en mode infini.
    pub endless_best: Vec<u32>,
    /// Bonus en réserve : annuler, place en plus, aimant, grue, mélanger (les deux derniers depuis la v0.6).
    pub boosters: Vec<u32>,
    pub sound: bool,
    /// Formes sur les voitures, en plus des couleurs.
    pub symbols: bool,
    /// Conseils déjà montrés.
    pub hints: Vec<String>,
    /// Par difficulté : version de la campagne à laquelle se rapportent `unlocked` et `done`
    /// (voir [`CAMPAIGN_VERSION`]). Absente des sauvegardes de la v0.1 : version 1.
    #[nserde(default)]
    pub campaign_ver: Vec<u32>,
    /// Victoires au total (campagnes et mode infini, toutes difficultés) : elles débloquent les bonus.
    #[nserde(default)]
    pub wins: u32,
    /// Par difficulté : meilleur nombre d'étoiles de chaque niveau de campagne (0 : jamais gagné, ou
    /// gagné avant que les étoiles existent).
    #[nserde(default)]
    pub stars: Vec<Vec<u8>>,
    /// Étoiles à dépenser dans la boutique.
    #[nserde(default)]
    pub star_wallet: u32,
    /// Étoiles gagnées depuis le début (les dépenses ne les retirent pas) : elles ouvrent des contenus.
    #[nserde(default)]
    pub stars_earned: u32,
    /// Faux dans les sauvegardes d'avant les étoiles (voir `upgrade`).
    #[nserde(default)]
    pub stars_init: bool,
    /// Cosmétiques achetés (identifiants de `cosmetics::ITEMS`).
    #[nserde(default)]
    pub owned: Vec<String>,
    /// Cosmétiques choisis (un par catégorie au plus).
    #[nserde(default)]
    pub equipped: Vec<String>,
    /// Par difficulté : progression dans le chapitre 2 (index du niveau suivant, 40 au départ).
    #[nserde(default)]
    pub unlocked2: Vec<u32>,
    /// Animations accélérées.
    #[nserde(default)]
    pub fast: bool,
    /// Vibrations coupées (elles sont actives par défaut).
    #[nserde(default)]
    pub no_vibrate: bool,
    /// Musique (v0.4). Active par défaut ; une sauvegarde plus ancienne prend la valeur de `sound`.
    #[nserde(default)]
    pub music: bool,
    /// Faux dans les sauvegardes d'avant la musique (voir `upgrade`).
    #[nserde(default)]
    pub music_init: bool,
    /// Par difficulté : progression dans le chapitre 3 (v0.5 ; index du niveau suivant, 60 au départ).
    #[nserde(default)]
    pub unlocked3: Vec<u32>,
    /// Défi du jour (v0.7) : un résultat par jour joué, dans l'ordre des numéros.
    #[nserde(default)]
    pub defi: Vec<DefiDay>,
    /// Volumes de la musique et des sons (1.1.0) : la position des curseurs, de 0 à 1. Une sauvegarde plus
    /// ancienne prend les valeurs par défaut, [`MUSIC_VOL`] et [`SOUND_VOL`].
    #[nserde(default_with = "default_music_vol")]
    pub music_vol: f32,
    #[nserde(default_with = "default_sound_vol")]
    pub sound_vol: f32,
    /// Par difficulté : étoiles déjà payées pour le niveau `endless_best` (« Rejouer » ne paie que l'amélioration).
    #[nserde(default)]
    pub endless_stars: Vec<u8>,
}

/// Résultat du défi d'un jour (v0.7, `docs/idees/defi_du_jour.md`, §5).
#[derive(Clone, Debug, Default, PartialEq, SerJson, DeJson)]
pub struct DefiDay {
    /// Numéro du défi (le n° 1 est le 01/12/2026).
    pub day: u32,
    /// Essais commencés : un essai compte dès son premier coup.
    #[nserde(default)]
    pub tries: u32,
    /// Essai de la première victoire (0 : pas encore réussi).
    #[nserde(default)]
    pub won_at: u32,
    /// Étoiles de la première victoire (le résultat officiel, celui du partage).
    #[nserde(default)]
    pub first_stars: u8,
    /// Meilleures étoiles (l'entraînement peut les améliorer).
    #[nserde(default)]
    pub stars: u8,
    /// Aides de la première victoire : [`AID_UNDO`], [`AID_HINT`], [`AID_BOOSTER`].
    #[nserde(default)]
    pub aids: u8,
    /// `DEFI_VERSION` du niveau de la première victoire.
    #[nserde(default)]
    pub ver: u32,
    /// Code court du niveau de la première victoire (`bouchon::defi::code`), repris par le partage.
    #[nserde(default)]
    pub code: String,
}

/// Aides d'une victoire au défi : Annuler ou « Reprendre là », l'indice du siège perdu, un bonus fort.
pub const AID_UNDO: u8 = 1;
pub const AID_HINT: u8 = 2;
pub const AID_BOOSTER: u8 = 4;

impl DefiDay {
    pub fn won(&self) -> bool {
        self.won_at > 0
    }

    /// Réussi au premier essai.
    pub fn first_try(&self) -> bool {
        self.won_at == 1
    }

    /// Étoiles déjà payées pour ce jour : les meilleures, plus celles du premier essai.
    fn paid(&self) -> u32 {
        if self.won() {
            self.stars as u32 + if self.first_try() { DEFI_FIRST_TRY_STARS } else { 0 }
        } else {
            0
        }
    }
}

/// Niveaux du chapitre 1 ; le chapitre 2 suit.
pub const CHAPTER_LEN: usize = 40;
/// Fin du chapitre 2 ; le chapitre 3 suit (v0.5).
pub const CHAPTER2_END: usize = 60;
/// Étoiles du chapitre 1 qui ouvrent le chapitre 2 sans finir le niveau 40.
pub const CHAPTER2_STARS: u32 = 60;
/// Étoiles du chapitre 2 qui ouvrent le chapitre 3 sans finir le niveau 60 : la moitié des 60 possibles,
/// comme pour le chapitre 2.
pub const CHAPTER3_STARS: u32 = 30;

/// Conseil « vu » quand le tutoriel a été joué ou passé.
pub const TUTORIAL: &str = "tuto";

/// Étoiles gagnées (au total) qui ouvrent le mode Expert.
pub const EXPERT_STARS: u32 = 45;

/// Bonus : annuler, place en plus, aimant, grue, mélanger (même ordre que `SaveData::boosters`).
pub const BOOSTERS: usize = 5;
/// Les bonus de la v0.1 à la v0.5 : annuler, place en plus, aimant.
const BOOSTERS_V05: usize = 3;
/// Victoires nécessaires pour débloquer chaque bonus. « + Place » arrive avec les places cadenassées
/// (niveau 8 de la campagne). La Grue (v0.6) se comprend d'un coup d'œil ; Mélanger, qui demande de lire
/// les couleurs de la file, vient après (`docs/idees/aides_v06.md`, §3).
pub const BOOSTER_UNLOCK: [u32; BOOSTERS] = [3, 7, 12, 18, 25];
/// Bonus offerts au moment du déblocage.
pub const BOOSTER_GIFT: u32 = 2;
/// Réserve maximale par bonus.
pub const MAX_BOOSTER: u32 = 5;

/// Ce qu'une victoire rapporte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinGift {
    /// Un bonus se débloque (avec `BOOSTER_GIFT` exemplaires).
    Unlocked(usize),
    /// Un exemplaire de plus d'un bonus déjà débloqué.
    Reward(usize),
    /// Réserves pleines : une étoile à dépenser à la place (elle n'avance pas les seuils).
    Star,
    None,
}

/// Position par défaut du curseur Musique : sous le haut du curseur, pour qu'on puisse monter la musique
/// (voir `sfx::volume_gain`).
pub const MUSIC_VOL: f32 = 0.8;
/// Position par défaut du curseur Sons : en haut, les bruitages ne montent pas plus fort qu'avant la 1.1.0.
pub const SOUND_VOL: f32 = 1.0;

fn default_music_vol() -> f32 {
    MUSIC_VOL
}

fn default_sound_vol() -> f32 {
    SOUND_VOL
}

fn valid_vol(v: f32, default: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        default
    }
}

impl Default for SaveData {
    fn default() -> SaveData {
        SaveData {
            skill: 1,
            lang: String::new(),
            unlocked: vec![0; SKILLS],
            done: vec![Vec::new(); SKILLS],
            endless: vec![1; SKILLS],
            endless_best: vec![0; SKILLS],
            endless_stars: vec![0; SKILLS],
            boosters: vec![0; BOOSTERS],
            sound: true,
            symbols: true,
            hints: Vec::new(),
            campaign_ver: CAMPAIGN_VERSION.to_vec(),
            wins: 0,
            stars: vec![Vec::new(); SKILLS],
            star_wallet: 0,
            stars_earned: 0,
            stars_init: true,
            owned: Vec::new(),
            equipped: Vec::new(),
            unlocked2: vec![CHAPTER_LEN as u32; SKILLS],
            fast: false,
            no_vibrate: false,
            music: true,
            music_init: true,
            music_vol: MUSIC_VOL,
            sound_vol: SOUND_VOL,
            unlocked3: vec![CHAPTER2_END as u32; SKILLS],
            defi: Vec::new(),
        }
    }
}

const KEY: &str = "bouchon_save_v2";

impl SaveData {
    pub fn load() -> SaveData {
        let (mut s, broken) = SaveData::parse(backend::read(KEY));
        if broken {
            // Illisible : on repart de zéro, mais l'ancienne est mise de côté avant la première écriture.
            backend::set_aside(KEY);
        }
        if s.upgrade() {
            s.store();
        }
        s
    }

    /// Un autre onglet du navigateur a enregistré : reprend ce qu'il a écrit, pour ne pas l'écraser au prochain
    /// `store`. Renvoie `true` si la sauvegarde a changé. Rien hors du web.
    pub fn sync_tabs(&mut self) -> bool {
        #[cfg(target_arch = "wasm32")]
        if backend::changed_elsewhere() {
            // Illisible : on garde la nôtre, le prochain `store` la réécrit.
            if let (mut other, false) = SaveData::parse(backend::read(KEY)) {
                other.upgrade();
                self.take_from_other_tab(other);
                return true;
            }
        }
        false
    }

    /// La difficulté et la langue restent celles de cet onglet : une partie en cours compte dans la sienne.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn take_from_other_tab(&mut self, other: SaveData) {
        let (skill, lang) = (self.skill, std::mem::take(&mut self.lang));
        *self = SaveData { skill, lang, ..other };
    }

    /// La sauvegarde lue, ou une neuve ; `true` si elle existe mais ne se lit pas.
    fn parse(read: Stored) -> (SaveData, bool) {
        match read {
            Stored::Absent => (SaveData::default(), false),
            Stored::Unreadable => (SaveData::default(), true),
            Stored::Text(t) => match SaveData::deserialize_json(&t) {
                Ok(s) => (s, false),
                Err(_) => (SaveData::default(), true),
            },
        }
    }

    /// Remet d'aplomb une sauvegarde lue : tailles des tableaux, bornes, étoiles des anciennes
    /// sauvegardes, et progression effacée pour chaque campagne dont les niveaux ont changé depuis.
    /// Renvoie `true` si quelque chose a changé (à enregistrer).
    fn upgrade(&mut self) -> bool {
        let s = self;
        // Sauvegarde d'avant le compte des victoires : la v0.1 (sans `campaign_ver`) et la v0.2.0 (avec, mais
        // sans `wins`). On y jouait avec les trois bonus. On compte ses victoires connues, et on garde les trois
        // bonus débloqués (pas plus). Depuis la v0.2.1, toute progression et tout bonus viennent de victoires
        // comptées : `wins` à 0 avec l'une ou l'autre ne se voit que dans ces sauvegardes.
        let played = s.done.iter().flatten().any(|&d| d) || s.endless.iter().any(|&e| e > 1) || s.boosters.iter().any(|&b| b > 0);
        if s.campaign_ver.is_empty() || (s.wins == 0 && played) {
            let done: usize = s.done.iter().map(|d| d.iter().filter(|&&x| x).count()).sum();
            let endless: u32 = s.endless.iter().map(|&e| e.saturating_sub(1)).sum();
            s.wins = s.wins.max(done as u32 + endless).max(BOOSTER_UNLOCK[BOOSTERS_V05 - 1]);
        }
        let mut changed = false;
        // v0.6 : la Grue et Mélanger. Une sauvegarde qui a déjà assez de victoires les trouve débloqués, avec
        // les bonus offerts au déblocage (`record_win` ne les donne qu'au seuil exact).
        if s.boosters.len() < BOOSTERS {
            let from = s.boosters.len().max(BOOSTERS_V05);
            s.boosters.resize(BOOSTERS, 0);
            for b in from..BOOSTERS {
                if s.booster_unlocked(b) {
                    s.boosters[b] = BOOSTER_GIFT;
                }
            }
            changed = true;
        }
        s.boosters.truncate(BOOSTERS);
        s.stars.resize(SKILLS, Vec::new());
        s.endless_stars.resize(SKILLS, 0);
        s.unlocked2.resize(SKILLS, CHAPTER_LEN as u32);
        // v0.5 : le chapitre 3 commence au niveau 61.
        s.unlocked3.resize(SKILLS, CHAPTER2_END as u32);
        // Sauvegarde d'avant les étoiles : ses victoires passées valent des étoiles.
        if !s.stars_init {
            s.stars_earned = s.stars_earned.max(2 * s.wins);
            s.star_wallet += s.wins;
            s.stars_init = true;
            changed = true;
        }
        // v0.4.1 : le tutoriel se joue au premier lancement. Qui a déjà joué ne le revoit pas (il reste dans le
        // menu, bouton « ? »).
        if !s.seen(TUTORIAL) && (s.wins > 0 || s.done.iter().flatten().any(|&d| d) || s.endless.iter().any(|&e| e > 1)) {
            s.mark_seen(TUTORIAL);
            changed = true;
        }
        // Un volume illisible ou hors de 0..1 reprend sa valeur par défaut, ou la borne la plus proche.
        s.music_vol = valid_vol(s.music_vol, MUSIC_VOL);
        s.sound_vol = valid_vol(s.sound_vol, SOUND_VOL);
        // Sauvegarde d'avant la musique : elle suit le réglage Son, pour ne pas surprendre qui l'avait coupé.
        if !s.music_init {
            s.music = s.sound;
            s.music_init = true;
            changed = true;
        }
        s.unlocked.resize(SKILLS, 0);
        s.done.resize(SKILLS, Vec::new());
        s.endless.resize(SKILLS, 1);
        s.endless_best.resize(SKILLS, 0);
        for e in &mut s.endless {
            *e = (*e).max(1);
        }
        s.skill = s.skill.min(SKILLS as u8 - 1);
        s.campaign_ver.resize(SKILLS, 1);
        for sk in 0..SKILLS {
            if s.campaign_ver[sk] != CAMPAIGN_VERSION[sk] {
                s.unlocked[sk] = 0;
                s.done[sk].clear();
                s.stars[sk].clear();
                s.unlocked2[sk] = CHAPTER_LEN as u32;
                s.unlocked3[sk] = CHAPTER2_END as u32;
                s.campaign_ver[sk] = CAMPAIGN_VERSION[sk];
                changed = true;
            }
        }
        changed
    }

    pub fn store(&self) {
        if !backend::write(KEY, &self.serialize_json()) {
            macroquad::logging::error!("sauvegarde impossible : stockage plein ou interdit");
        }
    }

    pub fn sk(&self) -> usize {
        (self.skill as usize).min(SKILLS - 1)
    }

    pub fn is_done(&self, i: usize) -> bool {
        self.done[self.sk()].get(i).copied().unwrap_or(false)
    }

    pub fn set_done(&mut self, i: usize) {
        let sk = self.sk();
        let d = &mut self.done[sk];
        if d.len() <= i {
            d.resize(i + 1, false);
        }
        d[i] = true;
        // Chaque chapitre a sa propre progression : gagner un niveau d'un chapitre atteint par les
        // étoiles n'ouvre pas les niveaux sautés du chapitre d'avant.
        if i < CHAPTER_LEN {
            self.unlocked[sk] = self.unlocked[sk].max(i as u32 + 1);
        } else if i < CHAPTER2_END {
            self.unlocked2[sk] = self.unlocked2[sk].max(i as u32 + 1);
        } else {
            self.unlocked3[sk] = self.unlocked3[sk].max(i as u32 + 1);
        }
    }

    /// Étoiles des niveaux du chapitre 1, pour la difficulté choisie.
    pub fn chapter1_stars(&self) -> u32 {
        (0..CHAPTER_LEN).map(|i| self.level_stars(i) as u32).sum()
    }

    /// Étoiles des niveaux du chapitre 2, pour la difficulté choisie.
    pub fn chapter2_stars(&self) -> u32 {
        (CHAPTER_LEN..CHAPTER2_END).map(|i| self.level_stars(i) as u32).sum()
    }

    /// Le chapitre 2 s'ouvre au niveau 40 fini, ou avec assez d'étoiles dans le chapitre 1.
    pub fn chapter2_open(&self) -> bool {
        self.is_done(CHAPTER_LEN - 1) || self.chapter1_stars() >= CHAPTER2_STARS
    }

    /// Le chapitre 3 s'ouvre au niveau 60 fini, ou avec assez d'étoiles dans le chapitre 2 (qu'il faut
    /// donc avoir ouvert).
    pub fn chapter3_open(&self) -> bool {
        self.is_done(CHAPTER2_END - 1) || (self.chapter2_open() && self.chapter2_stars() >= CHAPTER3_STARS)
    }

    /// Un niveau de campagne est-il ouvert ?
    pub fn level_open(&self, i: usize) -> bool {
        if i < CHAPTER_LEN {
            i as u32 <= self.unlocked[self.sk()]
        } else if i < CHAPTER2_END {
            self.chapter2_open() && i as u32 <= self.unlocked2[self.sk()].max(CHAPTER_LEN as u32)
        } else {
            self.chapter3_open() && i as u32 <= self.unlocked3[self.sk()].max(CHAPTER2_END as u32)
        }
    }

    /// Prochain niveau à jouer dans une campagne de `len` niveaux (`None` : tout est fini) : la suite du
    /// chapitre 1, puis du 2, puis du 3, chacun s'il est ouvert.
    pub fn next_level(&self, len: usize) -> Option<usize> {
        let u1 = self.unlocked[self.sk()] as usize;
        if u1 < CHAPTER_LEN.min(len) {
            return Some(u1);
        }
        let u2 = (self.unlocked2[self.sk()] as usize).max(CHAPTER_LEN);
        if len > CHAPTER_LEN && self.chapter2_open() && u2 < CHAPTER2_END.min(len) {
            return Some(u2);
        }
        let u3 = (self.unlocked3[self.sk()] as usize).max(CHAPTER2_END);
        (len > CHAPTER2_END && self.chapter3_open() && u3 < len).then_some(u3)
    }

    pub fn unlocked(&self) -> u32 {
        self.unlocked[self.sk()]
    }

    pub fn endless(&self) -> u32 {
        self.endless[self.sk()]
    }

    /// Niveau `n` du mode infini gagné avec `stars` étoiles. Comme en campagne, seule l'amélioration paie quand
    /// on rejoue le niveau qu'on vient de gagner. Renvoie les étoiles nouvellement gagnées.
    pub fn endless_won(&mut self, n: u32, stars: u8) -> u32 {
        let sk = self.sk();
        self.endless[sk] = n + 1;
        let paid = match n.cmp(&self.endless_best[sk]) {
            std::cmp::Ordering::Greater => 0,
            std::cmp::Ordering::Equal => self.endless_stars[sk],
            std::cmp::Ordering::Less => 3,
        };
        if n >= self.endless_best[sk] {
            self.endless_best[sk] = n;
            self.endless_stars[sk] = paid.max(stars);
        }
        self.add_stars(stars.saturating_sub(paid) as u32)
    }

    /// Niveau de campagne gagné avec `stars` étoiles : enregistre la victoire et le meilleur score.
    /// Renvoie les étoiles nouvellement gagnées (seule l'amélioration compte).
    pub fn campaign_won(&mut self, i: usize, stars: u8) -> u32 {
        let before = self.level_stars(i);
        self.set_done(i);
        let sk = self.sk();
        let st = &mut self.stars[sk];
        if st.len() <= i {
            st.resize(i + 1, 0);
        }
        st[i] = before.max(stars);
        self.add_stars(stars.saturating_sub(before) as u32)
    }

    /// Meilleur nombre d'étoiles d'un niveau de campagne ; un niveau gagné avant les étoiles en vaut 1.
    pub fn level_stars(&self, i: usize) -> u8 {
        let s = self.stars[self.sk()].get(i).copied().unwrap_or(0);
        if s == 0 && self.is_done(i) {
            1
        } else {
            s
        }
    }

    fn add_stars(&mut self, n: u32) -> u32 {
        self.star_wallet += n;
        self.stars_earned += n;
        n
    }

    /// Le défi du jour est-il ouvert ? Il faut [`DEFI_WINS`] victoires.
    pub fn defi_open(&self) -> bool {
        self.wins >= DEFI_WINS
    }

    /// Résultat du défi n° `day`, s'il a été joué.
    pub fn defi_day(&self, day: u32) -> Option<&DefiDay> {
        self.defi.binary_search_by_key(&day, |d| d.day).ok().map(|i| &self.defi[i])
    }

    fn defi_mut(&mut self, day: u32) -> &mut DefiDay {
        let i = match self.defi.binary_search_by_key(&day, |d| d.day) {
            Ok(i) => i,
            Err(i) => {
                self.defi.insert(i, DefiDay { day, ..Default::default() });
                i
            }
        };
        &mut self.defi[i]
    }

    /// Un essai du défi n° `day` commence (son premier coup). Après la première victoire, c'est de
    /// l'entraînement : rien ne change.
    pub fn defi_attempt(&mut self, day: u32) {
        let d = self.defi_mut(day);
        if !d.won() {
            d.tries += 1;
        }
    }

    /// Essais perdus du défi n° `day` avant celui qui commence (0 une fois réussi) : ils règlent le coup de
    /// pouce gradué.
    pub fn defi_fails(&self, day: u32) -> u32 {
        self.defi_day(day).filter(|d| !d.won()).map_or(0, |d| d.tries)
    }

    /// Défi n° `day` gagné avec `stars` étoiles et les aides `aids`. La première victoire fixe le résultat
    /// officiel ; ensuite, seules les meilleures étoiles bougent. Seule l'amélioration paie, une fois par jour,
    /// plus [`DEFI_FIRST_TRY_STARS`] au premier essai. Renvoie les étoiles gagnées, et si c'est la première
    /// victoire du jour.
    pub fn defi_won(&mut self, day: u32, stars: u8, aids: u8, code: &str) -> (u32, bool) {
        let d = self.defi_mut(day);
        let before = d.paid();
        let first = !d.won();
        if first {
            d.won_at = d.tries.max(1);
            d.tries = d.won_at;
            d.first_stars = stars;
            d.aids = aids;
            d.ver = DEFI_VERSION;
            d.code = code.to_string();
        }
        d.stars = d.stars.max(stars);
        let gain = d.paid() - before;
        (self.add_stars(gain), first)
    }

    /// Défis réussis parmi les n° `from` à `to`.
    pub fn defi_won_between(&self, from: u32, to: u32) -> u32 {
        self.defi.iter().filter(|d| d.day >= from && d.day <= to && d.won()).count() as u32
    }

    /// Une difficulté est-elle ouverte ? Expert demande `EXPERT_STARS` étoiles gagnées.
    pub fn skill_open(&self, sk: usize) -> bool {
        sk != Skill::Expert.index() || self.stars_earned >= EXPERT_STARS
    }

    pub fn booster_unlocked(&self, b: usize) -> bool {
        self.wins >= BOOSTER_UNLOCK[b]
    }

    /// Compte une victoire : débloque un bonus (et en offre quelques-uns), ou en rapporte un, celui
    /// dont la réserve est la plus basse (à égalité, en tournant).
    pub fn record_win(&mut self) -> WinGift {
        self.wins += 1;
        if let Some(b) = (0..BOOSTERS).find(|&b| BOOSTER_UNLOCK[b] == self.wins) {
            self.boosters[b] = (self.boosters[b] + BOOSTER_GIFT).min(MAX_BOOSTER);
            return WinGift::Unlocked(b);
        }
        let turn = self.wins as usize % BOOSTERS;
        let pick = (0..BOOSTERS)
            .filter(|&b| self.booster_unlocked(b) && self.boosters[b] < MAX_BOOSTER)
            .min_by_key(|&b| (self.boosters[b], (b + BOOSTERS - turn) % BOOSTERS));
        match pick {
            Some(b) => {
                self.boosters[b] += 1;
                WinGift::Reward(b)
            }
            None if self.booster_unlocked(0) => {
                self.star_wallet += 1;
                WinGift::Star
            }
            None => WinGift::None,
        }
    }

    /// Vibre `ms` millisecondes si le joueur n'a pas coupé les vibrations.
    pub fn buzz(&self, ms: u32) {
        if !self.no_vibrate {
            crate::haptics::vibrate(ms);
        }
    }

    pub fn seen(&self, hint: &str) -> bool {
        self.hints.iter().any(|h| h == hint)
    }

    pub fn mark_seen(&mut self, hint: &str) {
        if !self.seen(hint) {
            self.hints.push(hint.to_string());
        }
    }
}

/// Langue du système (téléphone, navigateur ou variable d'environnement), si on peut la lire.
pub fn system_locale() -> Option<String> {
    backend::locale()
}

/// Ce que le stockage rend pour une clé.
#[derive(Debug, PartialEq)]
enum Stored {
    Absent,
    /// Présente, mais la lecture échoue (erreur du disque, texte abîmé).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Unreadable,
    Text(String),
}

#[cfg(target_arch = "wasm32")]
mod backend {
    use super::Stored;

    /// Version du plugin JS `bouchon_storage` (vérifiée par le chargeur de miniquad).
    #[no_mangle]
    pub extern "C" fn bouchon_storage_crate_version() -> u32 {
        1
    }

    extern "C" {
        fn bouchon_storage_get(key_ptr: *const u8, key_len: u32) -> u32;
        fn bouchon_storage_take(dst: *mut u8, len: u32);
        fn bouchon_storage_set(key_ptr: *const u8, key_len: u32, val_ptr: *const u8, val_len: u32);
        fn bouchon_locale_get() -> u32;
        fn bouchon_storage_changed() -> u32;
    }

    fn take(n: u32) -> Option<String> {
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        unsafe { bouchon_storage_take(buf.as_mut_ptr(), n) };
        String::from_utf8(buf).ok()
    }

    pub fn read(key: &str) -> Stored {
        take(unsafe { bouchon_storage_get(key.as_ptr(), key.len() as u32) }).map_or(Stored::Absent, Stored::Text)
    }

    /// Un échec (quota, navigation privée) est signalé dans la console par `bouchon_storage.js`.
    pub fn write(key: &str, value: &str) -> bool {
        unsafe { bouchon_storage_set(key.as_ptr(), key.len() as u32, value.as_ptr(), value.len() as u32) }
        true
    }

    /// Un autre onglet a-t-il enregistré depuis le dernier appel ?
    pub fn changed_elsewhere() -> bool {
        unsafe { bouchon_storage_changed() != 0 }
    }

    /// Garde une copie de la valeur sous `<clé>.bak`.
    pub fn set_aside(key: &str) {
        if let Stored::Text(t) = read(key) {
            write(&format!("{key}.bak"), &t);
        }
    }

    pub fn locale() -> Option<String> {
        take(unsafe { bouchon_locale_get() })
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod backend {
    use super::Stored;
    use std::io::Write;
    use std::path::{Path, PathBuf};

    fn dir() -> Option<PathBuf> {
        #[cfg(target_os = "android")]
        {
            // Le dossier que donne Android : bon aussi dans un profil secondaire et pour un APK d'essai (autre nom
            // de paquet). À défaut, le chemin fixe d'avant.
            static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
            let fixed = option_env!("BOUCHON_ANDROID_FILES").unwrap_or("/data/data/fr.guiwald.bouchon/files");
            return Some(DIR.get_or_init(|| crate::android_info::files_dir().map_or_else(|| PathBuf::from(fixed), PathBuf::from)).clone());
        }
        #[cfg(not(target_os = "android"))]
        home_dir()
    }

    #[cfg(not(target_os = "android"))]
    fn home_dir() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        let mut p = PathBuf::from(home);
        if cfg!(target_os = "macos") {
            p.push("Library/Application Support/bouchon");
        } else {
            p.push(".local/share/bouchon");
        }
        Some(p)
    }

    pub fn read(key: &str) -> Stored {
        dir().map_or(Stored::Absent, |d| read_in(&d, key))
    }

    pub fn write(key: &str, value: &str) -> bool {
        dir().is_some_and(|d| write_in(&d, key, value).is_ok())
    }

    pub fn set_aside(key: &str) {
        if let Some(d) = dir() {
            set_aside_in(&d, key);
        }
    }

    pub(super) fn read_in(d: &Path, key: &str) -> Stored {
        match std::fs::read_to_string(d.join(format!("{key}.json"))) {
            Ok(t) => Stored::Text(t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Stored::Absent,
            Err(_) => Stored::Unreadable,
        }
    }

    /// Écrit à côté, puis renomme : une écriture ratée laisse l'ancienne sauvegarde intacte. `sync_all` avant le
    /// renommage : une coupure de batterie ne laisse pas un fichier vide.
    pub(super) fn write_in(d: &Path, key: &str, value: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(d)?;
        let tmp = d.join(format!("{key}.json.tmp"));
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(value.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&tmp, d.join(format!("{key}.json")))
    }

    /// Renomme la sauvegarde en `<clé>.json.bak` (puis `.bak2` à `.bak9` : une copie n'en écrase pas une autre,
    /// sauf la dernière).
    pub(super) fn set_aside_in(d: &Path, key: &str) {
        let name = |n: u32| d.join(if n == 1 { format!("{key}.json.bak") } else { format!("{key}.json.bak{n}") });
        let to = (1..9).map(name).find(|p| !p.exists()).unwrap_or_else(|| name(9));
        let _ = std::fs::rename(d.join(format!("{key}.json")), to);
    }

    #[cfg(target_os = "android")]
    pub fn locale() -> Option<String> {
        crate::android_info::locale()
    }

    #[cfg(not(target_os = "android"))]
    pub fn locale() -> Option<String> {
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty() && v != "C" && v != "POSIX")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une sauvegarde illisible (JSON tronqué, texte abîmé) est mise de côté, jamais écrasée ; absente, elle ne
    /// l'est pas ; une seconde copie n'écrase pas la première.
    #[test]
    fn unreadable_save_is_set_aside() {
        let d = std::env::temp_dir().join(format!("bouchon_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(backend::read_in(&d, "k"), Stored::Absent);
        assert!(!SaveData::parse(Stored::Absent).1);
        let good = SaveData { wins: 7, ..Default::default() }.serialize_json();
        backend::write_in(&d, "k", &good).unwrap();
        let (s, broken) = SaveData::parse(backend::read_in(&d, "k"));
        assert_eq!((s.wins, broken), (7, false));
        for (bad, bak) in [(&good.as_bytes()[..good.len() / 2], "k.json.bak"), (&b"\xff\xfe{"[..], "k.json.bak2")] {
            std::fs::write(d.join("k.json"), bad).unwrap();
            let (s, broken) = SaveData::parse(backend::read_in(&d, "k"));
            assert_eq!((s.wins, broken), (0, true));
            backend::set_aside_in(&d, "k");
            backend::write_in(&d, "k", &s.serialize_json()).unwrap();
            assert_eq!(std::fs::read(d.join(bak)).unwrap(), bad);
        }
        assert_eq!(std::fs::read(d.join("k.json.bak")).unwrap(), &good.as_bytes()[..good.len() / 2]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Volumes (1.1.0) : une sauvegarde d'avant les curseurs prend les valeurs par défaut, sans rien perdre ;
    /// une valeur hors de 0..1 est ramenée à la borne ; les volumes se relisent tels qu'écrits.
    #[test]
    fn volumes_default_clamp_and_round_trip() {
        let v100 = r#"{"skill":1,"lang":"fr","unlocked":[0,0,0,0],"done":[[],[],[],[]],"endless":[1,1,1,1],"endless_best":[0,0,0,0],"boosters":[5,5,5,1,1],"sound":false,"symbols":true,"hints":[],"music":true,"music_init":true}"#;
        let mut s = SaveData::deserialize_json(v100).expect("sauvegarde de la 1.0.0 illisible");
        s.upgrade();
        assert_eq!((s.music_vol, s.sound_vol, s.sound, s.music), (MUSIC_VOL, SOUND_VOL, false, true));
        let mut s = SaveData::deserialize_json(&v100.replace(r#""music_init":true"#, r#""music_init":true,"music_vol":1.7,"sound_vol":-0.2"#)).unwrap();
        s.upgrade();
        assert_eq!((s.music_vol, s.sound_vol), (1.0, 0.0));
        let mut s = SaveData::default();
        (s.music_vol, s.sound_vol) = (0.35, 0.6);
        let back = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert_eq!((back.music_vol, back.sound_vol), (0.35, 0.6));
    }

    /// Une sauvegarde de la v0.1 (sans `campaign_ver`) se lit encore ; seules les campagnes
    /// régénérées perdent leur progression, le reste est gardé.
    #[test]
    fn old_save_keeps_settings_and_resets_changed_campaigns() {
        let old = r#"{"skill":2,"lang":"fr","unlocked":[5,40,40],"done":[[true,true],[true],[true,true,true]],"endless":[1,3,4],"endless_best":[0,2,3],"boosters":[4,1,0],"sound":false,"symbols":true,"hints":["tap"]}"#;
        let mut s = SaveData::deserialize_json(old).expect("ancienne sauvegarde illisible");
        assert!(s.upgrade());
        assert_eq!((s.skill, s.lang.as_str(), s.sound), (2, "fr", false));
        // Ses trois bonus, et rien de plus : la Grue et Mélanger restent à gagner.
        assert_eq!(s.boosters, vec![4, 1, 0, 0, 0]);
        assert!(s.booster_unlocked(2) && !s.booster_unlocked(3));
        assert_eq!(s.endless, vec![1, 3, 4, 1]);
        let before = [(5u32, 2usize), (40, 1), (40, 3)];
        for sk in 0..3 {
            if CAMPAIGN_VERSION[sk] != 1 {
                assert_eq!((s.unlocked[sk], s.done[sk].len()), (0, 0), "difficulté {sk}");
            } else {
                assert_eq!((s.unlocked[sk], s.done[sk].len()), before[sk], "difficulté {sk}");
            }
        }
        assert_eq!(s.campaign_ver, CAMPAIGN_VERSION.to_vec());
        // Une fois à jour, plus rien ne bouge.
        assert!(!s.upgrade());
        let again = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert_eq!(again.campaign_ver, CAMPAIGN_VERSION.to_vec());
    }

    /// Seule l'amélioration rapporte des étoiles ; la réserve et le total suivent.
    #[test]
    fn stars_count_once_per_level() {
        let mut s = SaveData::default();
        assert_eq!(s.campaign_won(4, 1), 1);
        assert_eq!(s.campaign_won(4, 3), 2);
        assert_eq!(s.campaign_won(4, 2), 0);
        assert_eq!(s.level_stars(4), 3);
        assert_eq!(s.endless_won(1, 2), 2);
        assert_eq!((s.star_wallet, s.stars_earned), (5, 5));
        assert!(!s.skill_open(Skill::Expert.index()) && s.skill_open(Skill::Hard.index()));
        s.stars_earned = EXPERT_STARS;
        assert!(s.skill_open(Skill::Expert.index()));
    }

    /// Mode infini : rejouer le niveau gagné ne paie que l'amélioration ; le niveau suivant paie en entier, dans
    /// chaque difficulté.
    #[test]
    fn endless_replay_pays_once() {
        let mut s = SaveData::default();
        assert_eq!([1, 1, 3, 3].map(|st| s.endless_won(1, st)), [1, 0, 2, 0]);
        assert_eq!([2, 3].map(|st| s.endless_won(2, st)), [2, 1]);
        assert_eq!((s.stars_earned, s.endless(), s.endless_best[s.sk()]), (6, 3, 2));
        s.skill = 0;
        assert_eq!(s.endless_won(1, 3), 3);
    }

    /// Web, deux onglets : on reprend la progression écrite par l'autre, en gardant la difficulté et la langue d'ici.
    #[test]
    fn other_tab_progress_is_taken() {
        let mut here = SaveData { skill: 2, lang: "es".into(), ..Default::default() };
        let mut there = SaveData { skill: 0, lang: "fr".into(), ..Default::default() };
        there.campaign_won(0, 3);
        here.take_from_other_tab(there);
        assert_eq!((here.skill, here.lang.as_str(), here.stars_earned), (2, "es", 3));
    }

    /// Une sauvegarde d'avant les étoiles reçoit des étoiles pour ses victoires passées.
    #[test]
    fn old_save_gets_stars_for_past_wins() {
        let v022 = r#"{"skill":1,"lang":"fr","unlocked":[0,0,0,0],"done":[[],[],[],[]],"endless":[1,1,1,1],"endless_best":[0,0,0,0],"boosters":[5,5,5],"sound":true,"symbols":true,"hints":[],"campaign_ver":[1,2,2,1],"wins":85}"#;
        let mut s = SaveData::deserialize_json(v022).unwrap();
        assert!(s.upgrade());
        assert_eq!((s.star_wallet, s.stars_earned), (85, 170));
        assert!(s.skill_open(Skill::Expert.index()));
        assert!(!s.upgrade());
    }

    /// Le chapitre 2 s'ouvre par le niveau 40 ou par les étoiles, et garde sa propre progression.
    #[test]
    fn chapter2_opening() {
        let mut s = SaveData::default();
        assert_eq!(s.next_level(60), Some(0));
        assert!(!s.level_open(40));
        // 60 étoiles dans le chapitre 1 (20 niveaux à 3 étoiles) ouvrent le chapitre 2...
        for i in 0..20 {
            s.campaign_won(i, 3);
        }
        assert!(s.chapter2_open() && s.level_open(40) && !s.level_open(41));
        // ... sans ouvrir les niveaux sautés du chapitre 1.
        s.campaign_won(40, 1);
        assert!(s.level_open(41) && !s.level_open(25));
        assert_eq!(s.next_level(60), Some(20));
        // Chapitre 1 fini : on continue dans le chapitre 2.
        for i in 20..40 {
            s.campaign_won(i, 1);
        }
        assert_eq!(s.next_level(60), Some(41));
        assert_eq!(s.next_level(40), None);
    }

    /// Charge un témoin de `testdata/` comme le jeu : lu, puis mis à jour. Relue, la sauvegarde à jour ne bouge
    /// plus. Renvoie le témoin tel quel et la sauvegarde à jour.
    fn witness(json: &str) -> (SaveData, SaveData) {
        let old = SaveData::deserialize_json(json.trim()).expect("témoin illisible");
        let mut s = old.clone();
        s.upgrade();
        let mut again = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert!(!again.upgrade(), "relue, la sauvegarde à jour bouge encore");
        assert_eq!(again.serialize_json(), s.serialize_json());
        (old, s)
    }

    /// La progression d'une difficulté est gardée au niveau près : niveaux gagnés et leurs étoiles (un niveau
    /// gagné avant les étoiles en vaut 1), chapitres, mode infini.
    fn keeps_progress(old: &SaveData, s: &SaveData, sk: usize) {
        let mut t = s.clone();
        t.skill = sk as u8;
        for i in 0..bouchon::campaign::CAMPAIGN_LEN {
            let done = old.done[sk].get(i) == Some(&true);
            let stars = old.stars.get(sk).and_then(|v| v.get(i)).copied().unwrap_or(0);
            assert_eq!((t.is_done(i), t.level_stars(i)), (done, if done { stars.max(1) } else { stars }), "difficulté {sk}, niveau {}", i + 1);
        }
        assert_eq!((t.unlocked[sk], t.endless[sk], t.endless_best[sk]), (old.unlocked[sk], old.endless[sk], old.endless_best[sk]), "difficulté {sk}");
        assert_eq!(t.unlocked2[sk], old.unlocked2.get(sk).copied().unwrap_or(CHAPTER_LEN as u32), "difficulté {sk}");
        assert_eq!(t.unlocked3[sk], old.unlocked3.get(sk).copied().unwrap_or(CHAPTER2_END as u32), "difficulté {sk}");
    }

    /// Réglages, langue, conseils et cosmétiques sont gardés ; la musique, absente avant la v0.4, suit le Son.
    /// Le joueur a déjà joué : le tutoriel est marqué vu.
    fn keeps_settings(old: &SaveData, s: &SaveData) {
        assert_eq!((s.skill, s.lang.as_str(), s.sound, s.symbols, s.fast, s.no_vibrate), (old.skill, old.lang.as_str(), old.sound, old.symbols, old.fast, old.no_vibrate));
        assert_eq!((s.music, s.music_init), (if old.music_init { old.music } else { old.sound }, true));
        assert!(old.hints.iter().all(|h| s.seen(h)) && s.seen(TUTORIAL));
        assert_eq!((&s.owned, &s.equipped), (&old.owned, &old.equipped));
    }

    /// Une sauvegarde de la v0.1.1 (`testdata/save_v0.1.1.json`, produite par son code ; la v0.1.0 a le même
    /// format). Facile, le mode infini, les bonus et les réglages sont gardés. Les campagnes Normal et Difficile,
    /// régénérées en v0.2.0, repartent de zéro : leurs niveaux n'existent plus (exception admise par Guillaume le
    /// 01/12/2026, `docs/v1.0.md`, §3). Les victoires, recomptées avec ces niveaux-là, rapportent leurs étoiles.
    #[test]
    fn v011_save_loads() {
        let (old, s) = witness(include_str!("../testdata/save_v0.1.1.json"));
        keeps_settings(&old, &s);
        keeps_progress(&old, &s, Skill::Easy.index());
        assert_eq!(s.done[Skill::Easy.index()].len(), 40);
        for sk in [Skill::Normal.index(), Skill::Hard.index()] {
            assert!(!old.done[sk].is_empty());
            assert_eq!((s.unlocked[sk], s.done[sk].len(), s.stars[sk].len()), (0, 0, 0), "difficulté {sk}");
            assert_eq!((s.endless[sk], s.endless_best[sk]), (old.endless[sk], old.endless_best[sk]), "difficulté {sk}");
        }
        // 40 + 17 + 6 niveaux et 8 + 2 victoires en mode infini : 73 victoires, payées en étoiles.
        assert_eq!((s.wins, s.star_wallet, s.stars_earned), (73, 73, 146));
        // Ses trois bonus, gardés ; la Grue et Mélanger débloqués, avec les 2 offerts.
        assert_eq!(s.boosters, vec![3, 5, 4, 2, 2]);
        assert!((0..BOOSTERS).all(|b| s.booster_unlocked(b)) && s.skill_open(Skill::Expert.index()));
        assert_eq!(s.campaign_ver, CAMPAIGN_VERSION.to_vec());
    }

    /// Une sauvegarde de la v0.2.0 : elle a déjà la version des campagnes, mais pas encore le compte des
    /// victoires. Jusqu'à la v0.9, ses trois bonus revenaient sous cadenas et ses victoires ne rapportaient
    /// aucune étoile. Elles sont maintenant recomptées, comme pour la v0.1 : rien ne se perd.
    #[test]
    fn v020_save_loads_without_loss() {
        let (old, s) = witness(include_str!("../testdata/save_v0.2.0.json"));
        keeps_settings(&old, &s);
        for sk in 0..3 {
            keeps_progress(&old, &s, sk);
        }
        // 5 + 28 + 9 niveaux et 5 victoires en mode infini.
        assert_eq!((s.wins, s.star_wallet, s.stars_earned), (47, 47, 94));
        assert_eq!(s.boosters, vec![5, 2, 4, 2, 2]);
        assert!((0..BOOSTERS).all(|b| s.booster_unlocked(b)) && s.skill_open(Skill::Expert.index()));
    }

    /// Une sauvegarde de la v0.2.1 (le compte des victoires) : rien ne se perd. Ses 63 victoires rapportent leurs
    /// étoiles (v0.2.3) et débloquent la Grue et Mélanger (v0.6).
    #[test]
    fn v021_save_loads_without_loss() {
        let (old, s) = witness(include_str!("../testdata/save_v0.2.1.json"));
        keeps_settings(&old, &s);
        for sk in 0..3 {
            keeps_progress(&old, &s, sk);
        }
        assert_eq!((s.wins, s.star_wallet, s.stars_earned), (63, 63, 126));
        assert_eq!(s.boosters, vec![4, 3, 1, 2, 2]);
    }

    /// Une sauvegarde de la v0.2.2, où Expert était ouvert à tous : ce joueur y a 5 niveaux et l'infini au
    /// niveau 3, pour 11 victoires. Tout est gardé, mais Expert demande 45 étoiles depuis la v0.2.3, et ses
    /// victoires n'en valent que 22 : il reste fermé jusque-là, et le jeu démarre en Difficile (`main`). Exception
    /// admise par Guillaume le 01/12/2026 (`docs/v1.0.md`, §3).
    #[test]
    fn v022_save_loads_with_expert_closed() {
        let (old, s) = witness(include_str!("../testdata/save_v0.2.2.json"));
        keeps_settings(&old, &s);
        for sk in 0..SKILLS {
            keeps_progress(&old, &s, sk);
        }
        assert_eq!((s.wins, s.star_wallet, s.stars_earned), (11, 11, 22));
        assert_eq!(s.boosters, vec![4, 5, 0, 0, 0]);
        assert!(s.sk() == Skill::Expert.index() && !s.skill_open(Skill::Expert.index()));
    }

    /// Une sauvegarde de la v0.2.3 (les étoiles et la boutique) : rien ne se perd. Le décor Bonbon, acheté quand
    /// il apparaissait aux victoires, est devenu un article de prestige (v0.3) : il reste à elle, et équipé.
    #[test]
    fn v023_save_loads_without_loss() {
        let (old, s) = witness(include_str!("../testdata/save_v0.2.3.json"));
        keeps_settings(&old, &s);
        for sk in 0..SKILLS {
            keeps_progress(&old, &s, sk);
        }
        assert_eq!((s.wins, s.star_wallet, s.stars_earned), (old.wins, old.star_wallet, old.stars_earned));
        assert_eq!(s.boosters, vec![3, 3, 5, 2, 2]);
        let candy = crate::cosmetics::ITEMS.iter().find(|i| i.id == "lot_candy").unwrap();
        assert!(candy.feat.is_some() && crate::cosmetics::owns(&s, candy));
        assert_eq!(crate::cosmetics::equipped(&s, crate::cosmetics::Cat::Lot).id, "lot_candy");
    }

    /// Une sauvegarde de la v0.3.2 (`testdata/save_v0.3.2.json`, produite par son code ; la v0.3.0 et la v0.3.1
    /// ont le même format) : rien ne se perd. La musique, ajoutée en v0.4, prend la valeur du Son, dans les deux
    /// cas ; la progression du chapitre 2 continue où elle en était.
    #[test]
    fn v032_save_loads_without_loss() {
        let v032 = include_str!("../testdata/save_v0.3.2.json");
        assert!(v032.contains(r#""sound":true"#));
        for sound in [true, false] {
            let (old, s) = witness(&v032.replace(r#""sound":true"#, &format!(r#""sound":{sound}"#)));
            keeps_settings(&old, &s);
            assert_eq!((s.sound, s.music), (sound, sound));
            for sk in 0..SKILLS {
                keeps_progress(&old, &s, sk);
            }
            assert_eq!((s.wins, s.star_wallet, s.stars_earned), (84, 191, 201));
            assert_eq!(s.boosters, vec![5, 5, 3, 2, 2]);
            // Normal : le chapitre 2, ouvert par les étoiles du chapitre 1, continue au niveau 46.
            let mut t = s.clone();
            t.skill = Skill::Normal.index() as u8;
            assert!(t.chapter2_open() && t.level_open(45) && !t.level_open(46));
            assert_eq!(t.next_level(bouchon::campaign::CAMPAIGN_LEN), Some(20));
        }
    }

    /// Une sauvegarde de la v0.4.0 : la musique coupée et le Son gardé (son propre réglage, gardé), et pas encore
    /// de tutoriel (v0.4.1), marqué vu puisqu'elle a joué. Facile a fini le chapitre 2 : le chapitre 3 (v0.5)
    /// s'ouvre au niveau 61.
    #[test]
    fn v040_save_loads_without_loss() {
        let (old, s) = witness(include_str!("../testdata/save_v0.4.0.json"));
        keeps_settings(&old, &s);
        assert!(s.sound && !s.music && !old.seen(TUTORIAL));
        for sk in 0..SKILLS {
            keeps_progress(&old, &s, sk);
        }
        assert_eq!((s.wins, s.star_wallet, s.stars_earned), (92, 276, 231));
        assert_eq!(s.boosters, vec![3, 5, 5, 2, 2]);
        let mut t = s.clone();
        t.skill = Skill::Easy.index() as u8;
        assert!(t.chapter3_open() && t.level_open(60) && !t.level_open(61));
        assert_eq!(t.next_level(bouchon::campaign::CAMPAIGN_LEN), Some(60));
    }

    /// Une sauvegarde de la v0.7.0 (le défi du jour), produite par son code : déjà à jour, elle se relit à
    /// l'identique, défi n° 1 compris (3 essais, réussi au troisième avec Annuler, 3 étoiles à l'entraînement).
    #[test]
    fn v070_save_loads_without_loss() {
        let v070 = include_str!("../testdata/save_v0.7.0.json").trim();
        let (old, s) = witness(v070);
        // À jour sauf les volumes (1.1.0) et les étoiles du dernier niveau infini, ajoutés à la fin.
        assert_eq!(s.serialize_json(), format!(r#"{},"music_vol":0.8,"sound_vol":1.0,"endless_stars":[0,0,0,0]}}"#, v070.strip_suffix('}').unwrap()));
        keeps_settings(&old, &s);
        for sk in 0..SKILLS {
            keeps_progress(&old, &s, sk);
        }
        let d = s.defi_day(1).expect("défi n° 1");
        assert_eq!((d.tries, d.won_at, d.first_stars, d.stars, d.aids, d.ver, d.code.as_str()), (3, 3, 2, 3, AID_UNDO, 1, "c243"));
        assert!(s.defi_open() && !d.first_try());
    }

    /// Une sauvegarde de la v0.4.2, produite par son code (`testdata/README.md`), se charge sans rien
    /// perdre : la sauvegarde à jour est la même, avec la progression du chapitre 3 ajoutée à la fin, et
    /// la Grue et Mélanger débloqués (143 victoires), avec leurs 2 bonus offerts (v0.6). Le
    /// chapitre 3 s'ouvre là où le niveau 60 est fini (Normal) ou par les étoiles du chapitre 2 (Facile),
    /// pas ailleurs.
    #[test]
    fn v042_save_loads_without_loss() {
        let v042 = include_str!("../testdata/save_v0.4.2.json").trim();
        let mut s = SaveData::deserialize_json(v042).expect("sauvegarde v0.4.2 illisible");
        s.upgrade();
        let base = v042.strip_suffix('}').unwrap().replace(r#""boosters":[5,5,4]"#, r#""boosters":[5,5,4,2,2]"#);
        assert_eq!(s.serialize_json(), format!(r#"{base},"unlocked3":[60,60,60,60],"defi":[],"music_vol":0.8,"sound_vol":1.0,"endless_stars":[0,0,0,0]}}"#));
        let old = SaveData::deserialize_json(v042).unwrap();
        // Réglages, porte-monnaie, bonus, cosmétiques, conseils.
        assert_eq!((s.sk(), s.lang.as_str(), s.sound, s.symbols, s.fast, s.music, s.no_vibrate), (1, "fr", true, false, true, false, false));
        assert_eq!((s.wins, s.star_wallet, s.stars_earned, s.boosters.clone()), (143, 450, 339, vec![5, 5, 4, 2, 2]));
        assert_eq!((s.owned.clone(), s.equipped.clone(), s.hints.len()), (old.owned.clone(), old.equipped.clone(), 10));
        assert!(s.seen(TUTORIAL) && s.skill_open(Skill::Expert.index()));
        // Progression : chaque niveau, chaque étoile, le mode infini.
        for sk in 0..SKILLS {
            s.skill = sk as u8;
            for i in 0..60 {
                assert_eq!((s.is_done(i), s.level_stars(i)), (old.done[sk].get(i) == Some(&true), old.stars[sk].get(i).copied().unwrap_or(0)), "{sk} {i}");
            }
            assert_eq!((s.endless(), s.unlocked()), (old.endless[sk], old.unlocked[sk]));
        }
        // Normal : les deux chapitres finis, le chapitre 3 ouvert au niveau 61.
        s.skill = 1;
        assert!(s.chapter3_open() && s.level_open(60) && !s.level_open(61));
        assert_eq!(s.next_level(80), Some(60));
        assert_eq!(s.next_level(60), None);
        // Facile : 32 étoiles dans le chapitre 2 ouvrent le chapitre 3 ; on continue le chapitre 1.
        s.skill = 0;
        assert_eq!(s.chapter2_stars(), 32);
        assert!(s.chapter3_open() && s.level_open(60) && s.level_open(52) && !s.level_open(53));
        assert_eq!(s.next_level(80), Some(20));
        // Difficile et Expert : fermé.
        for sk in [2, 3] {
            s.skill = sk;
            assert!(!s.chapter3_open() && !s.level_open(60));
        }
        // Enregistrée puis relue : plus rien ne bouge.
        let mut again = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert!(!again.upgrade());
        assert_eq!(again.serialize_json(), s.serialize_json());
    }

    /// Une sauvegarde de la v0.6.0, produite par son code (`testdata/README.md`), se charge sans rien perdre : la
    /// sauvegarde à jour est la même, avec la liste des défis (vide) ajoutée à la fin. Rien d'autre ne bouge :
    /// réglages, porte-monnaie, les cinq bonus, cosmétiques, conseils, progression, mode infini.
    #[test]
    fn v060_save_loads_without_loss() {
        let v060 = include_str!("../testdata/save_v0.6.0.json").trim();
        let mut s = SaveData::deserialize_json(v060).expect("sauvegarde v0.6.0 illisible");
        assert!(!s.upgrade(), "rien à mettre à jour");
        assert_eq!(s.serialize_json(), format!(r#"{},"defi":[],"music_vol":0.8,"sound_vol":1.0,"endless_stars":[0,0,0,0]}}"#, v060.strip_suffix('}').unwrap()));
        let old = SaveData::deserialize_json(v060).unwrap();
        assert_eq!((s.sk(), s.lang.as_str(), s.sound, s.symbols, s.fast, s.music, s.no_vibrate), (3, "fr", true, false, true, false, true));
        assert_eq!((s.wins, s.star_wallet, s.stars_earned, s.boosters.clone()), (160, 493, 379, vec![3, 2, 5, 5, 3]));
        assert_eq!((s.owned.clone(), s.equipped.clone(), s.hints.len()), (old.owned.clone(), old.equipped.clone(), 14));
        assert!(s.seen("hint") && s.seen("bonus_crane") && s.seen("bonus_shuffle") && s.skill_open(Skill::Expert.index()));
        for sk in 0..SKILLS {
            s.skill = sk as u8;
            for i in 0..80 {
                assert_eq!((s.is_done(i), s.level_stars(i)), (old.done[sk].get(i) == Some(&true), old.stars[sk].get(i).copied().unwrap_or(0)), "{sk} {i}");
            }
            assert_eq!((s.endless(), s.unlocked(), s.endless_best[sk]), (old.endless[sk], old.unlocked[sk], old.endless_best[sk]));
            assert_eq!((s.unlocked2[sk], s.unlocked3[sk]), (old.unlocked2[sk], old.unlocked3[sk]));
        }
        // 160 victoires : le défi est ouvert, encore vierge.
        assert!(s.defi_open() && s.defi.is_empty() && s.defi_day(1).is_none());
        // Enregistrée puis relue : plus rien ne bouge.
        let mut again = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert!(!again.upgrade());
        assert_eq!(again.serialize_json(), s.serialize_json());
    }

    /// Le défi : un essai compte dès son premier coup ; la première victoire fixe le résultat officiel ; seule
    /// l'amélioration paie, une fois par jour, plus une étoile au premier essai.
    #[test]
    fn defi_attempts_and_stars() {
        let mut s = SaveData::default();
        assert!(!s.defi_open());
        s.wins = DEFI_WINS;
        assert!(s.defi_open());
        // Jour 3 : réussi du premier coup avec 2 étoiles (2 + 1), puis 3 étoiles à l'entraînement (+ 1).
        s.defi_attempt(3);
        assert_eq!(s.defi_won(3, 2, AID_UNDO, "a3f9"), (2 + DEFI_FIRST_TRY_STARS, true));
        s.defi_attempt(3);
        assert_eq!(s.defi_won(3, 3, 0, "a3f9"), (1, false));
        assert_eq!(s.defi_won(3, 3, 0, "a3f9"), (0, false));
        let d = s.defi_day(3).unwrap();
        assert_eq!((d.tries, d.won_at, d.first_stars, d.stars, d.aids, d.ver, d.code.as_str()), (1, 1, 2, 3, AID_UNDO, DEFI_VERSION, "a3f9"));
        assert!(d.first_try() && d.won());
        // Jour 1 : deux essais perdus (le coup de pouce les compte), réussi au troisième avec 3 étoiles.
        for _ in 0..2 {
            s.defi_attempt(1);
        }
        assert_eq!(s.defi_fails(1), 2);
        s.defi_attempt(1);
        assert_eq!(s.defi_won(1, 3, 0, "0b12"), (3, true));
        assert_eq!(s.defi_fails(1), 0);
        let d = s.defi_day(1).unwrap();
        assert_eq!((d.tries, d.won_at, d.first_try()), (3, 3, false));
        // Les jours restent rangés ; le compte des réussites.
        s.defi_attempt(2);
        assert_eq!(s.defi.iter().map(|d| d.day).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(s.defi_won_between(1, 31), 2);
        assert_eq!((s.star_wallet, s.stars_earned), (2 + DEFI_FIRST_TRY_STARS + 1 + 3, 2 + DEFI_FIRST_TRY_STARS + 1 + 3));
        // Aller et retour JSON.
        let again = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert_eq!(again.defi, s.defi);
    }

    /// Le chapitre 3 a sa propre progression : un niveau gagné n'ouvre que le suivant du chapitre 3.
    #[test]
    fn chapter3_progress() {
        let mut s = SaveData::default();
        for i in 0..60 {
            s.campaign_won(i, 1);
        }
        assert_eq!(s.next_level(80), Some(60));
        s.campaign_won(60, 3);
        assert!(s.level_open(61) && !s.level_open(62));
        assert_eq!((s.unlocked3[1], s.next_level(80)), (61, Some(61)));
        for i in 61..80 {
            s.campaign_won(i, 2);
        }
        assert_eq!(s.next_level(80), None);
    }

    #[test]
    fn fresh_save_is_current() {
        let mut s = SaveData::default();
        assert!(s.music && s.music_init);
        assert!(!s.upgrade());
        // Premier lancement : le tutoriel n'est pas encore vu.
        assert!(!s.seen(TUTORIAL));
        assert_eq!((s.wins, s.boosters.clone()), (0, vec![0; BOOSTERS]));
        assert!((0..BOOSTERS).all(|b| !s.booster_unlocked(b)));
    }

    /// Une ancienne sauvegarde garde ses trois bonus débloqués et sa réserve.
    #[test]
    fn old_save_keeps_its_boosters() {
        let old = r#"{"skill":0,"lang":"","unlocked":[2,0,0],"done":[[true,true],[],[]],"endless":[1,1,1],"endless_best":[0,0,0],"boosters":[3,2,2],"sound":true,"symbols":true,"hints":[]}"#;
        let mut s = SaveData::deserialize_json(old).unwrap();
        s.upgrade();
        assert!((0..3).all(|b| s.booster_unlocked(b)) && !s.booster_unlocked(3));
        assert_eq!(s.boosters, vec![3, 2, 2, 0, 0]);
    }

    /// Les bonus arrivent un par un, au fil des victoires, puis chaque victoire en rapporte un.
    #[test]
    fn boosters_unlock_one_by_one() {
        let mut s = SaveData::default();
        let mut unlocked_at = Vec::new();
        for w in 1..=30u32 {
            let before = s.boosters.clone();
            match s.record_win() {
                WinGift::Unlocked(b) => {
                    unlocked_at.push((b, w));
                    assert_eq!(s.boosters[b], before[b] + BOOSTER_GIFT);
                }
                WinGift::Reward(b) => {
                    assert!(s.booster_unlocked(b));
                    assert_eq!(s.boosters[b], before[b] + 1);
                    // Le bonus le moins fourni parmi ceux débloqués.
                    assert!((0..BOOSTERS).filter(|&c| s.booster_unlocked(c)).all(|c| before[b] <= before[c]));
                }
                // Réserves pleines : une étoile à dépenser, sans avancer le total gagné.
                WinGift::Star => assert!((0..BOOSTERS).filter(|&c| s.booster_unlocked(c)).all(|c| before[c] == MAX_BOOSTER)),
                WinGift::None => assert!(w < BOOSTER_UNLOCK[0]),
            }
            assert!(s.boosters.iter().all(|&n| n <= MAX_BOOSTER));
            for b in 0..BOOSTERS {
                assert_eq!(s.booster_unlocked(b), w >= BOOSTER_UNLOCK[b]);
                if !s.booster_unlocked(b) {
                    assert_eq!(s.boosters[b], 0);
                }
            }
        }
        assert_eq!(unlocked_at, vec![(0, 3), (1, 7), (2, 12), (3, 18), (4, 25)]);
    }

    /// Une sauvegarde de la v0.5.0, produite par son code (`testdata/README.md`), se charge sans rien
    /// perdre : la sauvegarde à jour est la même, avec la Grue et Mélanger ajoutés à la réserve. Elle a
    /// 152 victoires : les deux sont débloqués, avec les 2 bonus offerts au déblocage. Avec 20 victoires,
    /// seule la Grue l'est.
    #[test]
    fn v050_save_loads_without_loss() {
        let v050 = include_str!("../testdata/save_v0.5.0.json").trim();
        let mut s = SaveData::deserialize_json(v050).expect("sauvegarde v0.5.0 illisible");
        assert!(s.upgrade());
        let expected = format!(r#"{},"defi":[],"music_vol":0.8,"sound_vol":1.0,"endless_stars":[0,0,0,0]}}"#, v050.replace(r#""boosters":[3,2,5]"#, r#""boosters":[3,2,5,2,2]"#).strip_suffix('}').unwrap());
        assert_eq!(s.serialize_json(), expected);
        let old = SaveData::deserialize_json(v050).unwrap();
        // Réglages, porte-monnaie, bonus, cosmétiques, conseils.
        assert_eq!((s.sk(), s.lang.as_str(), s.sound, s.symbols, s.fast, s.music, s.no_vibrate), (3, "fr", true, false, true, false, true));
        assert_eq!((s.wins, s.star_wallet, s.stars_earned, s.boosters.clone()), (152, 474, 360, vec![3, 2, 5, 2, 2]));
        assert!((0..BOOSTERS).all(|b| s.booster_unlocked(b)));
        assert_eq!((s.owned.clone(), s.equipped.clone(), s.hints.clone()), (old.owned.clone(), old.equipped.clone(), old.hints.clone()));
        assert!(s.seen(TUTORIAL) && s.seen("bench") && !s.seen("bonus_crane") && s.skill_open(Skill::Expert.index()));
        // Progression : chaque niveau des trois chapitres, chaque étoile, le mode infini.
        for sk in 0..SKILLS {
            s.skill = sk as u8;
            for i in 0..80 {
                assert_eq!((s.is_done(i), s.level_stars(i)), (old.done[sk].get(i) == Some(&true), old.stars[sk].get(i).copied().unwrap_or(0)), "{sk} {i}");
            }
            assert_eq!((s.endless(), s.unlocked(), s.unlocked2[sk], s.unlocked3[sk]), (old.endless[sk], old.unlocked[sk], old.unlocked2[sk], old.unlocked3[sk]));
        }
        s.skill = 1;
        assert_eq!(s.next_level(80), Some(66));
        s.skill = 0;
        assert!(s.chapter3_open() && s.level_open(62) && !s.level_open(63));
        // Enregistrée puis relue : plus rien ne bouge.
        let mut again = SaveData::deserialize_json(&s.serialize_json()).unwrap();
        assert!(!again.upgrade());
        assert_eq!(again.serialize_json(), s.serialize_json());
        // Avec 20 victoires : la Grue seulement.
        let mut t = SaveData::deserialize_json(&v050.replace(r#""wins":152"#, r#""wins":20"#)).unwrap();
        t.upgrade();
        assert_eq!(t.boosters, vec![3, 2, 5, 2, 0]);
        assert!(t.booster_unlocked(3) && !t.booster_unlocked(4));
    }
}
