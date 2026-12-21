//! Foreign houses, the succession and the split of a realm (ideas §76 and the
//! extension of §90: a will and a regency; okf/features/houses-succession.md).
//!
//! Five houses led by the game live beside the players. Each realm meets them
//! one after another, and each house keeps its own stance and standing towards
//! that realm. The ruler of a realm ages with game time; when he dies, his heir
//! follows. If the danger of a dispute is high at that moment, the discontented
//! worlds split off and deliver nothing until the realm is one again.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::universe::{Good, Place};
use crate::world::{EventKind, PlayerId, World};

/// A house led by the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HouseId {
    /// An old trading house of humans.
    Veyr,
    /// A clan of the Glutgeborenen.
    Askar,
    /// A tree people on a single world.
    Thal,
    /// A dynasty of the Eternal.
    Nekh,
    /// A brood mother.
    Skarr,
    /// The Schürferbund von Ordal: the sixth house, born of a won uprising
    /// (ideas §89). It never appears by time (not in [`HouseId::ALL`]).
    Bund,
}

impl HouseId {
    /// Every house, in the order a realm meets them.
    pub const ALL: &[HouseId] = &[
        HouseId::Veyr,
        HouseId::Askar,
        HouseId::Thal,
        HouseId::Nekh,
        HouseId::Skarr,
    ];

    /// The key in window keys and actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            HouseId::Veyr => "veyr",
            HouseId::Askar => "askar",
            HouseId::Thal => "thal",
            HouseId::Nekh => "nekh",
            HouseId::Skarr => "skarr",
            HouseId::Bund => "bund",
        }
    }

    /// The house of a key.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .chain([HouseId::Bund])
            .find(|house| house.code() == code)
    }

    /// The name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            HouseId::Veyr => "Haus Veyr",
            HouseId::Askar => "Glutsippe Askar",
            HouseId::Thal => "Hain von Thal",
            HouseId::Nekh => "Dynastie Nekh-Amun",
            HouseId::Skarr => "Brutmutter Skarr",
            HouseId::Bund => "Schürferbund von Ordal",
        }
    }

    /// Who leads it.
    #[must_use]
    pub fn leader(self) -> &'static str {
        match self {
            HouseId::Veyr => "Matriarchin Odalys Veyr",
            HouseId::Askar => "Erzvater Borr Askar",
            HouseId::Thal => "Sprecherin Yllin",
            HouseId::Nekh => "Der Erwachte Nekh-Amun",
            HouseId::Skarr => "Die Stimme der Brutmutter",
            HouseId::Bund => "Der Rat der Schürfer",
        }
    }

    /// What it is.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            HouseId::Veyr => "Ein altes Handelshaus. Es hält die Tore seines Systems und lebt vom Zoll.",
            HouseId::Askar => "Glutgeborene mit eigenem Stollenreich, stolz und eidtreu.",
            HouseId::Thal => "Ein Baumvolk, das eine einzige Welt bewohnt und sie nie verlässt.",
            HouseId::Nekh => {
                "Eine Dynastie der Ewigen ist erwacht. Sie zählt in Jahrtausenden und hält deine Welten für ihre alten Gruftwelten."
            }
            HouseId::Skarr => "Ein Schwarm ohne Hof und ohne Verträge. Er wächst, solange ihn niemand aufhält.",
            HouseId::Bund => {
                "Die Schürfer von Ordal haben sich erhoben und gesiegt. Sie halten die einzige Quelle von Richtquarz."
            }
        }
    }

    /// What the house wants of the realm.
    #[must_use]
    pub fn wish(self) -> &'static str {
        match self {
            HouseId::Veyr => "Zollfreiheit für ihre Frachter in deinem Raum",
            HouseId::Askar => "einen Sitz in deinem Rat",
            HouseId::Thal => "dass niemand in ihrem System schürft",
            HouseId::Nekh => "ihre alte Gruftwelt zurück",
            HouseId::Skarr => "Raum zum Wachsen",
            HouseId::Bund => "dass niemand sie wieder in die Stollen zwingt",
        }
    }

    /// The stance the house takes when it first shows itself.
    #[must_use]
    pub fn first_stance(self) -> Stance {
        match self {
            HouseId::Askar => Stance::Vassal,
            HouseId::Thal => Stance::Neutral,
            HouseId::Veyr | HouseId::Nekh | HouseId::Skarr | HouseId::Bund => Stance::Rival,
        }
    }

    /// Whether the house claims a world of the realm (by marriage or by old right).
    #[must_use]
    pub fn claims(self) -> bool {
        matches!(self, HouseId::Askar | HouseId::Nekh)
    }

    fn start_standing(self) -> Param {
        match self {
            HouseId::Veyr => Param::HousesStandingVeyr,
            HouseId::Askar => Param::HousesStandingAskar,
            HouseId::Thal => Param::HousesStandingThal,
            HouseId::Nekh => Param::HousesStandingNekh,
            HouseId::Skarr => Param::HousesStandingSkarr,
            HouseId::Bund => Param::HousesStandingBund,
        }
    }
}

/// How a house stands to a realm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stance {
    /// Sworn to the realm: pays tribute.
    Vassal,
    /// Bound by marriage or contract; shares the realm's side in a dispute.
    Ally,
    /// Neither.
    Neutral,
    /// Against the realm.
    Rival,
}

impl Stance {
    /// The German label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Stance::Vassal => "Vasall",
            Stance::Ally => "Verbündeter",
            Stance::Neutral => "neutral",
            Stance::Rival => "Gegenspieler",
        }
    }

    /// What a house of this stance does when it sends envoys on its own.
    #[must_use]
    pub fn plea(self) -> (&'static str, &'static str) {
        match self {
            Stance::Vassal => (
                "bittet",
                "Dein Vasall bittet um Schutz für seine Grenzwelten. Zwei Fregatten für einige Tage würden reichen.",
            ),
            Stance::Ally => (
                "bittet",
                "Dein Verbündeter bittet um Beistand gegen Plünderer an seiner Grenze.",
            ),
            Stance::Neutral => (
                "bietet an",
                "Das Haus bietet einen Handel an: ihre Waren gegen freien Durchflug.",
            ),
            Stance::Rival => (
                "fordert",
                "Das Haus fordert, was es will, und gibt dir nicht viel Zeit.",
            ),
        }
    }
}

/// What a realm can offer or demand of a house.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Deal {
    /// Receive the first envoys with gifts.
    Greet,
    /// Hear the first envoys and promise nothing.
    Hear,
    /// Leave the first envoys at the gate.
    Rebuff,
    /// Offer the fief: they swear the oath if they respect the realm.
    Fief,
    /// Propose a marriage: an alliance with a claim on both sides.
    Marriage,
    /// Demand a tribute once.
    Tribute,
    /// Grant their wish.
    Grant,
    /// Give a vassal a seat in the council.
    Seat,
    /// Raise the levy of a vassal.
    Levy,
    /// Release a vassal from the oath.
    Release,
    /// Close a trade pact with a neutral house.
    Pact,
}

impl Deal {
    /// Every deal.
    pub const ALL: &[Deal] = &[
        Deal::Greet,
        Deal::Hear,
        Deal::Rebuff,
        Deal::Fief,
        Deal::Marriage,
        Deal::Tribute,
        Deal::Grant,
        Deal::Seat,
        Deal::Levy,
        Deal::Release,
        Deal::Pact,
    ];

    /// The key in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Deal::Greet => "gruss",
            Deal::Hear => "kuehl",
            Deal::Rebuff => "abweis",
            Deal::Fief => "lehen",
            Deal::Marriage => "ehe",
            Deal::Tribute => "tribut",
            Deal::Grant => "gewaehr",
            Deal::Seat => "sitz",
            Deal::Levy => "abgabe",
            Deal::Release => "frei",
            Deal::Pact => "pakt",
        }
    }

    /// The deal of a key.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|deal| deal.code() == code)
    }

    /// The label of its button.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Deal::Greet => "Gesandte empfangen",
            Deal::Hear => "Kühl anhören",
            Deal::Rebuff => "Vor dem Tor stehen lassen",
            Deal::Fief => "Das Lehen anbieten",
            Deal::Marriage => "Eine Ehe vorschlagen",
            Deal::Tribute => "Tribut fordern",
            Deal::Grant => "Ihren Wunsch gewähren",
            Deal::Seat => "Einen Sitz im Rat geben",
            Deal::Levy => "Die Abgabe erhöhen",
            Deal::Release => "Aus dem Eid entlassen",
            Deal::Pact => "Einen Handelspakt schließen",
        }
    }

    /// The deals open to a realm with a house in this state.
    #[must_use]
    pub fn open_to(relation: &Relation) -> &'static [Deal] {
        if !relation.greeted {
            return &[Deal::Greet, Deal::Hear, Deal::Rebuff];
        }
        match relation.stance {
            Stance::Rival => &[Deal::Fief, Deal::Marriage, Deal::Tribute, Deal::Grant],
            Stance::Vassal if relation.levied => &[Deal::Seat, Deal::Release],
            Stance::Vassal => &[Deal::Seat, Deal::Levy, Deal::Release],
            Stance::Neutral => &[Deal::Pact, Deal::Grant, Deal::Fief],
            Stance::Ally => &[],
        }
    }
}

/// Who can inherit the throne.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Candidate {
    /// The daughter, a general.
    Daughter,
    /// The nephew, a merchant.
    Nephew,
    /// The estates choose.
    Council,
}

impl Candidate {
    /// Every candidate.
    pub const ALL: &[Candidate] = &[Candidate::Daughter, Candidate::Nephew, Candidate::Council];

    /// The key in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Candidate::Daughter => "tochter",
            Candidate::Nephew => "neffe",
            Candidate::Council => "rat",
        }
    }

    /// The candidate of a key.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|candidate| candidate.code() == code)
    }

    /// What the candidate is and can.
    #[must_use]
    pub fn role(self) -> &'static str {
        match self {
            Candidate::Daughter => "Tochter · Feldherrin",
            Candidate::Nephew => "Neffe · Händler",
            Candidate::Council => "Die Stände bestimmen",
        }
    }

    /// What the realm gains under this heir.
    #[must_use]
    pub fn gain(self) -> &'static str {
        match self {
            Candidate::Daughter => "Ein Feldherr: stärkere Flotten",
            Candidate::Nephew => "Ein Händler: bessere Preise an der Börse, treuere Berater",
            Candidate::Council => "Höchste Anerkennung: kein Erbstreit um die Krone",
        }
    }

    /// What it costs.
    #[must_use]
    pub fn price(self) -> &'static str {
        match self {
            Candidate::Daughter => "Das Volk fürchtet sie; wer übergangen wird, merkt es sich",
            Candidate::Nephew => "Schwach im Krieg",
            Candidate::Council => "Du weißt nicht, wen du bekommst",
        }
    }
}

/// The first names of the candidates, by the seat of the realm: daughters.
const DAUGHTERS: &[&str] = &["Ilse", "Mira", "Tamsin", "Edda", "Runa", "Svea", "Alwine", "Greta"];
/// … and nephews.
const NEPHEWS: &[&str] = &[
    "Corvin", "Aldo", "Benno", "Lothar", "Henrik", "Ansgar", "Volker", "Konrad",
];
/// The family names of the realms.
const FAMILIES: &[&str] = &[
    "Vael",
    "Morrow",
    "Halden",
    "Kestor",
    "Ostrin",
    "Varga",
    "Lindqvist",
    "Tarne",
];

fn pick(names: &[&'static str], index: u32) -> &'static str {
    let length = u32::try_from(names.len()).unwrap_or(u32::MAX).max(1);
    names[usize::try_from(index % length).unwrap_or_default()]
}

/// A request a house sent on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Plea {
    /// When the envoys came.
    pub asked: GameMs,
    /// When they leave without an answer.
    pub deadline: GameMs,
    /// The stance of the house when it asked, which sets what it asks.
    pub stance: Stance,
}

/// How one house stands to one realm.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Relation {
    /// When the house showed itself.
    pub appeared: GameMs,
    /// Whether the realm has received its first envoys.
    pub greeted: bool,
    /// Vassal, ally, neutral or rival.
    pub stance: Stance,
    /// How well the house thinks of the realm, 0 to 100.
    pub standing: i64,
    /// The world of the realm the house claims.
    pub claim: Option<Place>,
    /// Envoys waiting for an answer.
    pub plea: Option<Plea>,
    /// When the last envoys were answered or left.
    pub last_plea: GameMs,
    /// When the last tribute of a vassal came in.
    pub last_tribute: GameMs,
    /// Whether the house sits in the council.
    pub council_seat: bool,
    /// Whether a vassal pays the raised levy.
    #[serde(default)]
    pub levied: bool,
}

/// The ruler of a realm.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ruler {
    /// The name.
    pub name: String,
    /// When the ruler took the throne.
    pub crowned: GameMs,
    /// The age in years at the crowning.
    pub crowned_years: i64,
}

/// The dynasty of a player: ruler, heirs, the houses it met and what split off.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Realm {
    /// When the realm was founded.
    pub founded: GameMs,
    /// The family name.
    pub family: String,
    /// The ruler.
    pub ruler: Ruler,
    /// The generation of the ruler (0 the founder).
    pub generation: u32,
    /// The heir named in the will, if any.
    pub heir: Option<Candidate>,
    /// While a young heir rules, the court decides more by itself.
    pub regency_until: Option<GameMs>,
    /// The houses the realm has met.
    pub houses: BTreeMap<HouseId, Relation>,
    /// The worlds that split off, and the house they follow (`None`: an own lord).
    pub seceded: BTreeMap<Place, Option<HouseId>>,
}

impl Realm {
    fn founded(settings: &Settings, moment: GameMs, seat: PlayerId) -> Self {
        Self {
            founded: moment,
            family: pick(FAMILIES, seat.0.saturating_sub(1)).to_owned(),
            ruler: Ruler {
                name: "Kommandant".to_owned(),
                crowned: moment,
                crowned_years: settings.value(Param::HousesRulerYearsStart, moment),
            },
            generation: 0,
            heir: None,
            regency_until: None,
            houses: BTreeMap::new(),
            seceded: BTreeMap::new(),
        }
    }

    /// The full name of a candidate.
    #[must_use]
    pub fn candidate_name(&self, seat: PlayerId, candidate: Candidate) -> String {
        let index = seat.0.saturating_sub(1).saturating_add(self.generation);
        match candidate {
            Candidate::Daughter => format!("{} {}", pick(DAUGHTERS, index), self.family),
            Candidate::Nephew => format!("{} {}", pick(NEPHEWS, index), self.family),
            Candidate::Council => "Wahl durch den Rat".to_owned(),
        }
    }

    /// The age of a candidate in whole years at `moment`.
    #[must_use]
    pub fn candidate_years(&self, settings: &Settings, moment: GameMs, candidate: Candidate) -> Option<i64> {
        let born = match candidate {
            Candidate::Daughter => settings.value(Param::HousesDaughterYears, self.ruler.crowned),
            Candidate::Nephew => settings.value(Param::HousesNephewYears, self.ruler.crowned),
            Candidate::Council => return None,
        };
        Some(born + years_between(settings, self.ruler.crowned, moment))
    }

    /// The age of the ruler in whole years at `moment`.
    #[must_use]
    pub fn ruler_years(&self, settings: &Settings, moment: GameMs) -> i64 {
        self.ruler.crowned_years + years_between(settings, self.ruler.crowned, moment)
    }

    /// When the ruler dies.
    #[must_use]
    pub fn death(&self, settings: &Settings) -> GameMs {
        let year = settings.value(Param::HousesYearMs, self.ruler.crowned).max(1);
        let left = settings
            .value(Param::HousesLifespanYears, self.ruler.crowned)
            .saturating_sub(self.ruler.crowned_years)
            .max(0);
        GameMs(self.ruler.crowned.0.saturating_add(left.saturating_mul(year)))
    }

    /// Whether `place` has split off.
    #[must_use]
    pub fn has_lost(&self, place: Place) -> bool {
        self.seceded.contains_key(&place)
    }
}

fn years_between(settings: &Settings, from: GameMs, until: GameMs) -> i64 {
    let year = settings.value(Param::HousesYearMs, from).max(1);
    (until.0 - from.0).max(0) / year
}

/// The houses and dynasties of a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Houses {
    /// The dynasty of every player.
    pub realms: BTreeMap<PlayerId, Realm>,
    /// Until when nothing is due per realm, so [`settle`] walks only the
    /// realms with something due. Stored under a new name: a world of the
    /// earlier form drops its old entry and finds the moments again.
    #[serde(default, rename = "resting")]
    pub quiet: Quiet,
}

/// Per realm the game time before which nothing of it is due, found with
/// one version of the settings. Commands find it the same way on every node,
/// so it is stored with the world. Whoever edits realms outside the rules
/// calls [`Quiet::forget`].
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Quiet {
    /// The version of the settings the moments were found with.
    #[serde(default)]
    version: Option<u64>,
    /// Per realm: before this moment nothing of it is due.
    #[serde(default)]
    ahead: BTreeMap<PlayerId, GameMs>,
}

impl Quiet {
    /// Drops what was found: the next [`settle`] walks every realm again.
    pub fn forget(&mut self) {
        self.version = None;
        self.ahead.clear();
    }

    /// Drops what was found for one realm.
    fn forget_realm(&mut self, seat: PlayerId) {
        self.ahead.remove(&seat);
    }

    fn holds(&self, seat: PlayerId, until: GameMs, version: u64) -> bool {
        self.version == Some(version) && self.ahead.get(&seat).is_some_and(|next| until < *next)
    }
}

impl Houses {
    /// Whether the world at `place` of `owner` has split off.
    #[must_use]
    pub fn is_lost(&self, owner: Option<PlayerId>, place: Place) -> bool {
        owner
            .and_then(|seat| self.realms.get(&seat))
            .is_some_and(|realm| realm.has_lost(place))
    }
}

/// How a realm ends a split.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reunion {
    /// Give the citizens a say: the worlds come back as free worlds.
    Voice,
    /// A contract of inheritance with the claiming house.
    Contract,
    /// Take them back with the fleet.
    Force,
}

impl Reunion {
    /// Every way.
    pub const ALL: &[Reunion] = &[Reunion::Voice, Reunion::Contract, Reunion::Force];

    /// The key in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Reunion::Voice => "volk",
            Reunion::Contract => "vertrag",
            Reunion::Force => "krieg",
        }
    }

    /// The way of a key.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|reunion| reunion.code() == code)
    }
}

/// A command of the houses and the succession.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HouseCommand {
    /// Offer or demand something of a house.
    Deal {
        /// Who.
        player: PlayerId,
        /// Of whom.
        house: HouseId,
        /// What.
        deal: Deal,
    },
    /// Answer the envoys of a house.
    Answer {
        /// Who.
        player: PlayerId,
        /// Whose envoys.
        house: HouseId,
        /// Yes or no.
        agree: bool,
    },
    /// Name the heir in the will.
    NameHeir {
        /// Who.
        player: PlayerId,
        /// Whom.
        candidate: Candidate,
    },
    /// Make the realm one again.
    Reunite {
        /// Who.
        player: PlayerId,
        /// How.
        reunion: Reunion,
    },
}

impl HouseCommand {
    /// The player who gives the command.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            HouseCommand::Deal { player, .. }
            | HouseCommand::Answer { player, .. }
            | HouseCommand::NameHeir { player, .. }
            | HouseCommand::Reunite { player, .. } => *player,
        }
    }

    /// The system of the game it belongs to.
    #[must_use]
    pub fn system(&self) -> crate::System {
        match self {
            HouseCommand::NameHeir { .. } | HouseCommand::Reunite { .. } => crate::System::Succession,
            HouseCommand::Deal { .. } | HouseCommand::Answer { .. } => crate::System::Relations,
        }
    }
}

/// What happened with houses and the succession.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HouseEvent {
    /// A house showed itself to a realm; its envoys wait.
    Appeared {
        /// The realm.
        player: PlayerId,
        /// The house.
        house: HouseId,
    },
    /// A deal with a house was made.
    Dealt {
        /// The realm.
        player: PlayerId,
        /// The house.
        house: HouseId,
        /// What.
        deal: Deal,
        /// Whether the house accepted (a fief can be refused).
        accepted: bool,
        /// Its standing afterwards.
        standing: i64,
        /// Its stance afterwards.
        stance: Stance,
    },
    /// A house sent envoys on its own.
    Pleaded {
        /// The realm.
        player: PlayerId,
        /// The house.
        house: HouseId,
        /// Until when they wait.
        deadline: GameMs,
    },
    /// The realm answered the envoys.
    Answered {
        /// The realm.
        player: PlayerId,
        /// The house.
        house: HouseId,
        /// Yes or no.
        agree: bool,
    },
    /// The envoys left without an answer.
    Lapsed {
        /// The realm.
        player: PlayerId,
        /// The house.
        house: HouseId,
    },
    /// A vassal paid its tribute.
    Tribute {
        /// The realm.
        player: PlayerId,
        /// The house.
        house: HouseId,
        /// The Adamant it paid to the capital.
        adamant: i64,
    },
    /// The heir was named in the will.
    HeirNamed {
        /// The realm.
        player: PlayerId,
        /// Whom.
        candidate: Candidate,
    },
    /// The ruler died and the heir took the throne.
    Succeeded {
        /// The realm.
        player: PlayerId,
        /// Who died.
        ruler: String,
        /// Who follows.
        successor: String,
        /// The danger at the moment of death.
        danger: i64,
        /// The worlds that split off.
        seceded: Vec<Place>,
        /// Until when a regency rules.
        regency_until: Option<GameMs>,
    },
    /// The regency ended.
    RegencyEnded {
        /// The realm.
        player: PlayerId,
    },
    /// The realm is one again.
    Reunited {
        /// The realm.
        player: PlayerId,
        /// How.
        reunion: Reunion,
        /// The worlds that came back.
        worlds: Vec<Place>,
    },
}

impl HouseEvent {
    /// The realm the event belongs to.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            HouseEvent::Appeared { player, .. }
            | HouseEvent::Dealt { player, .. }
            | HouseEvent::Pleaded { player, .. }
            | HouseEvent::Answered { player, .. }
            | HouseEvent::Lapsed { player, .. }
            | HouseEvent::Tribute { player, .. }
            | HouseEvent::HeirNamed { player, .. }
            | HouseEvent::Succeeded { player, .. }
            | HouseEvent::RegencyEnded { player }
            | HouseEvent::Reunited { player, .. } => *player,
        }
    }
}

/// Why the houses refused a command.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HouseRefusal {
    /// The realm has not met this house.
    #[error("Dieses Haus kennst du noch nicht")]
    Unknown,
    /// The deal does not fit the stance of the house.
    #[error("Das geht mit diesem Haus gerade nicht")]
    NotOpen,
    /// No envoys wait.
    #[error("Es warten keine Gesandten")]
    NoPlea,
    /// Nothing has split off.
    #[error("Dein Reich ist nicht gespalten")]
    NotSplit,
    /// No house claims anything.
    #[error("Kein Haus erhebt Anspruch")]
    NoClaimant,
    /// The capital does not hold the price.
    #[error("Zu teuer: {0} Adamant nötig")]
    CannotPay(i64),
    /// The heir is already named.
    #[error("Diese Wahl gilt schon")]
    AlreadyNamed,
    /// Under the law „Republik“ the houses elect the heir (§91).
    #[error("Unter der Republik wählen die Häuser; ein Testament gilt nicht")]
    Republic,
}

/// How near a dispute is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Alarm {
    /// The realm stands.
    Calm,
    /// People talk.
    Talk,
    /// A dispute threatens; the realm splits if the ruler dies now.
    Dispute,
}

/// The danger of a succession dispute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Danger {
    /// 0 to the maximum.
    pub value: i64,
    /// How near a dispute is.
    pub level: Alarm,
    /// What drives it, in German.
    pub reasons: Vec<String>,
}

/// One world of the realm in a dispute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    /// The world.
    pub place: Place,
    /// Its mood.
    pub mood: i64,
    /// Whether it would split off.
    pub falls: bool,
    /// The house it would follow (`None` an own lord).
    pub follows: Option<HouseId>,
}

/// The mood of a world as the houses read it: the mood of the politics of
/// the game (B4, [`crate::politics::mood`]).
#[must_use]
pub fn mood(world: &World, settings: &Settings, moment: GameMs, place: Place) -> i64 {
    crate::politics::mood(world, settings, moment, place)
}

/// The house that would back a rival heir: met, with a claim, not allied, the
/// one that likes the realm least.
#[must_use]
pub fn claimant(realm: &Realm) -> Option<HouseId> {
    realm
        .houses
        .iter()
        .filter(|(house, relation)| house.claims() && relation.greeted && relation.stance != Stance::Ally)
        .min_by_key(|(_, relation)| relation.standing)
        .map(|(house, _)| *house)
}

fn own_worlds(world: &World, player: PlayerId) -> Vec<Place> {
    world.universe.worlds_of(player).map(|(place, _)| *place).collect()
}

fn capital(world: &World, player: PlayerId) -> Option<Place> {
    world.players.get(&player).and_then(|seat| seat.capital)
}

/// Where each non-capital world of `player` would stand if the ruler died now.
#[must_use]
pub fn sides(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Vec<Side> {
    sides_by(world, settings, moment, player, &|place| {
        mood(world, settings, moment, place)
    })
}

/// [`sides`] with the mood of each world from `feel`.
fn sides_by(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    feel: &dyn Fn(Place) -> i64,
) -> Vec<Side> {
    let Some(realm) = world.houses.realms.get(&player) else {
        return Vec::new();
    };
    let loyal = settings.value(Param::HousesMoodLoyal, moment);
    let follow = settings.value(Param::HousesMoodFollowClaimant, moment);
    let rival = claimant(realm);
    let home = capital(world, player);
    own_worlds(world, player)
        .into_iter()
        .filter(|place| Some(*place) != home && !realm.has_lost(*place))
        .map(|place| {
            let feeling = feel(place);
            let falls = feeling < loyal;
            let follows = rival.filter(|house| {
                falls
                    && (realm.houses.get(house).and_then(|relation| relation.claim) == Some(place) || feeling < follow)
            });
            Side {
                place,
                mood: feeling,
                falls,
                follows,
            }
        })
        .collect()
}

/// The danger of a succession dispute in the realm of `player` at `moment`.
#[must_use]
pub fn danger(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Danger {
    danger_by(world, settings, moment, player, &|place| {
        mood(world, settings, moment, place)
    })
}

/// [`danger`] with the mood of each world from `feel`.
fn danger_by(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    feel: &dyn Fn(Place) -> i64,
) -> Danger {
    let value = |param| settings.value(param, moment);
    let Some(realm) = world.houses.realms.get(&player) else {
        return Danger {
            value: 0,
            level: Alarm::Calm,
            reasons: Vec::new(),
        };
    };
    let mut total = 0;
    let mut reasons = Vec::new();
    // §91: under the law „Republik“ the houses elect; the succession is not open.
    if realm.heir.is_none() && !crate::republic::elects_ruler(world, player) {
        total += value(Param::HousesDangerOpen);
        reasons.push("Die Thronfolge ist offen".to_owned());
    }
    let murmuring: Vec<String> = sides_by(world, settings, moment, player, feel)
        .iter()
        .filter(|side| side.falls)
        .map(|side| world_name(world, side.place))
        .collect();
    if !murmuring.is_empty() {
        total += value(Param::HousesDangerLowWorld) * i64::try_from(murmuring.len()).unwrap_or(i64::MAX);
        reasons.push(format!(
            "{} {}",
            murmuring.join(" und "),
            if murmuring.len() == 1 { "murrt" } else { "murren" }
        ));
    }
    for (house, relation) in &realm.houses {
        if !relation.greeted {
            continue;
        }
        if house.claims() && relation.stance != Stance::Ally && relation.standing < value(Param::HousesClaimBelow) {
            total += value(Param::HousesDangerClaim);
            let target = relation
                .claim
                .map_or_else(|| "deine Krone".to_owned(), |place| world_name(world, place));
            reasons.push(format!("{} erhebt Anspruch auf {target}", house.name()));
        }
        if relation.stance == Stance::Vassal && relation.standing < value(Param::HousesVassalDoubtBelow) {
            total += value(Param::HousesDangerVassal);
            reasons.push(format!("{} zweifelt an seinem Eid", house.name()));
        }
    }
    let total = total.min(value(Param::HousesDangerMax));
    let level = if total >= value(Param::HousesDangerSplit) {
        Alarm::Dispute
    } else if total >= value(Param::HousesDangerTalk) {
        Alarm::Talk
    } else {
        Alarm::Calm
    };
    Danger {
        value: total,
        level,
        reasons,
    }
}

/// The name of a world, or its place.
#[must_use]
pub fn world_name(world: &World, place: Place) -> String {
    world
        .universe
        .planets
        .get(&place)
        .map_or_else(|| place.to_string(), |planet| planet.name.clone())
}

/// Lets the time of the houses pass until `until`: houses show themselves,
/// envoys come and leave, vassals pay, rulers die and regencies end. Returns
/// the events with the game time each one took effect, in order.
pub fn settle(world: &mut World, settings: &Settings, until: GameMs) -> Vec<(GameMs, EventKind)> {
    let version = settings.version();
    if world.houses.quiet.version != Some(version) {
        world.houses.quiet.forget();
        world.houses.quiet.version = Some(version);
    }
    let seats: Vec<(PlayerId, GameMs)> = world
        .players
        .iter()
        .filter(|(seat, _)| !world.houses.quiet.holds(**seat, until, version))
        .map(|(seat, player)| (*seat, player.joined))
        .collect();
    let mut happened = Vec::new();
    for (seat, joined) in seats {
        let mut next = GameMs(i64::MAX);
        world
            .houses
            .realms
            .entry(seat)
            .or_insert_with(|| Realm::founded(settings, joined, seat));
        meet(world, settings, seat, until, &mut happened, &mut next);
        envoys(world, settings, seat, until, &mut happened, &mut next);
        tribute(world, settings, seat, until, &mut happened, &mut next);
        reign(world, settings, seat, until, &mut happened, &mut next);
        world.houses.quiet.ahead.insert(seat, next);
    }
    happened.sort_by_key(|(moment, _)| *moment);
    happened
}

fn house_event(moment: GameMs, event: HouseEvent) -> (GameMs, EventKind) {
    (moment, EventKind::Houses(event))
}

fn meet(
    world: &mut World,
    settings: &Settings,
    seat: PlayerId,
    until: GameMs,
    happened: &mut Vec<(GameMs, EventKind)>,
    next: &mut GameMs,
) {
    // Scanning the planets is costly with many players: only when a claiming
    // house actually appears now.
    let home = capital(world, seat);
    let universe = &world.universe;
    let mut newest: Option<Option<Place>> = None;
    let Some(realm) = world.houses.realms.get_mut(&seat) else {
        return;
    };
    for (index, house) in HouseId::ALL.iter().enumerate() {
        if realm.houses.contains_key(house) {
            continue;
        }
        let first = settings.value(Param::HousesMeetFirstMs, realm.founded);
        let every = settings.value(Param::HousesMeetEveryMs, realm.founded);
        let order = i64::try_from(index).unwrap_or(i64::MAX);
        let appears = GameMs(
            realm
                .founded
                .0
                .saturating_add(first)
                .saturating_add(every.saturating_mul(order)),
        );
        if appears > until {
            *next = (*next).min(appears);
            break;
        }
        realm.houses.insert(
            *house,
            Relation {
                appeared: appears,
                greeted: false,
                stance: house.first_stance(),
                standing: settings.value(house.start_standing(), appears),
                claim: if house.claims() {
                    *newest.get_or_insert_with(|| {
                        universe
                            .worlds_of(seat)
                            .map(|(place, _)| *place)
                            .filter(|place| Some(*place) != home)
                            .max()
                    })
                } else {
                    None
                },
                plea: None,
                last_plea: appears,
                last_tribute: appears,
                council_seat: false,
                levied: false,
            },
        );
        happened.push(house_event(
            appears,
            HouseEvent::Appeared {
                player: seat,
                house: *house,
            },
        ));
    }
}

/// The Schürferbund von Ordal arises as a sixth house: every realm knows it
/// at once, as a rival (ideas §89, a won uprising).
pub fn arise_bund(world: &mut World, settings: &Settings, moment: GameMs) {
    for realm in world.houses.realms.values_mut() {
        realm.houses.entry(HouseId::Bund).or_insert_with(|| Relation {
            appeared: moment,
            greeted: true,
            stance: HouseId::Bund.first_stance(),
            standing: settings.value(HouseId::Bund.start_standing(), moment),
            claim: None,
            plea: None,
            last_plea: moment,
            last_tribute: moment,
            council_seat: false,
            levied: false,
        });
    }
    world.houses.quiet.forget();
}

/// Every house a realm knows thinks less of it by `loss` points.
pub fn lose_standing(world: &mut World, player: PlayerId, loss: i64) {
    if let Some(realm) = world.houses.realms.get_mut(&player) {
        for relation in realm.houses.values_mut() {
            relation.standing = (relation.standing - loss).max(0);
        }
    }
    world.houses.quiet.forget();
}

fn envoys(
    world: &mut World,
    settings: &Settings,
    seat: PlayerId,
    until: GameMs,
    happened: &mut Vec<(GameMs, EventKind)>,
    next: &mut GameMs,
) {
    let Some(realm) = world.houses.realms.get_mut(&seat) else {
        return;
    };
    for (house, relation) in &mut realm.houses {
        if !relation.greeted {
            continue;
        }
        loop {
            if let Some(plea) = relation.plea {
                if plea.deadline > until {
                    *next = (*next).min(plea.deadline);
                    break;
                }
                relation.plea = None;
                relation.last_plea = plea.deadline;
                relation.standing = clamp_standing(
                    settings,
                    relation.standing - settings.value(Param::HousesPleaLapseLoss, plea.deadline),
                    plea.deadline,
                );
                happened.push(house_event(
                    plea.deadline,
                    HouseEvent::Lapsed {
                        player: seat,
                        house: *house,
                    },
                ));
                continue;
            }
            let asked = GameMs(
                relation
                    .last_plea
                    .0
                    .saturating_add(settings.value(Param::HousesPleaEveryMs, relation.last_plea)),
            );
            if asked > until {
                *next = (*next).min(asked);
                break;
            }
            let deadline = GameMs(
                asked
                    .0
                    .saturating_add(settings.value(Param::HousesPleaDeadlineMs, asked)),
            );
            relation.plea = Some(Plea {
                asked,
                deadline,
                stance: relation.stance,
            });
            happened.push(house_event(
                asked,
                HouseEvent::Pleaded {
                    player: seat,
                    house: *house,
                    deadline,
                },
            ));
        }
    }
}

fn tribute(
    world: &mut World,
    settings: &Settings,
    seat: PlayerId,
    until: GameMs,
    happened: &mut Vec<(GameMs, EventKind)>,
    next: &mut GameMs,
) {
    let home = capital(world, seat);
    let Some(realm) = world.houses.realms.get_mut(&seat) else {
        return;
    };
    for (house, relation) in &mut realm.houses {
        if relation.stance != Stance::Vassal {
            continue;
        }
        loop {
            let every = settings
                .value(Param::HousesTributeEveryMs, relation.last_tribute)
                .max(1);
            let payday = GameMs(relation.last_tribute.0.saturating_add(every));
            if payday > until {
                *next = (*next).min(payday);
                break;
            }
            relation.last_tribute = payday;
            let base = settings.value(Param::HousesTributeAdamant, payday);
            let adamant = if relation.levied {
                let mille = settings.value(Param::HousesLevyPermille, payday);
                base.saturating_add(base.saturating_mul(mille) / crate::universe::PER_MILLE)
            } else {
                base
            };
            if let Some(planet) = home.and_then(|place| world.universe.planets.get_mut(&place)) {
                let stock = planet.stock.entry(Good::Adamant).or_default();
                *stock = stock.saturating_add(adamant);
            }
            happened.push(house_event(
                payday,
                HouseEvent::Tribute {
                    player: seat,
                    house: *house,
                    adamant,
                },
            ));
        }
    }
}

fn reign(
    world: &mut World,
    settings: &Settings,
    seat: PlayerId,
    until: GameMs,
    happened: &mut Vec<(GameMs, EventKind)>,
    next: &mut GameMs,
) {
    loop {
        let Some(realm) = world.houses.realms.get_mut(&seat) else {
            return;
        };
        if let Some(end) = realm.regency_until
            && end <= until
            && end <= realm.death(settings)
        {
            realm.regency_until = None;
            happened.push(house_event(end, HouseEvent::RegencyEnded { player: seat }));
        }
        let dies = realm.death(settings);
        if let Some(end) = realm.regency_until {
            // still running: it ends later, or only with the ruler
            *next = (*next).min(end);
        }
        if dies > until {
            *next = (*next).min(dies);
            return;
        }
        if dies <= realm.ruler.crowned {
            // a ruler crowned at or past the lifespan never dies of age:
            // otherwise the heirs would follow one another without end
            return;
        }
        let event = succeed(world, settings, seat, dies);
        happened.push(house_event(dies, event));
    }
}

/// The ruler of `seat` dies at `moment`: the heir follows, and if the danger is
/// high the discontented worlds split off.
fn succeed(world: &mut World, settings: &Settings, seat: PlayerId, moment: GameMs) -> HouseEvent {
    let peril = danger(world, settings, moment, seat);
    let falling: Vec<Side> = if peril.level == Alarm::Dispute {
        sides(world, settings, moment, seat)
            .into_iter()
            .filter(|side| side.falls)
            .collect()
    } else {
        Vec::new()
    };
    // §91: under the law „Republik“ the houses elect the heir; a will has no force.
    let chosen = crate::republic::elects_ruler(world, seat).then(|| crate::republic::elected(world, seat).0);
    let Some(realm) = world.houses.realms.get_mut(&seat) else {
        return HouseEvent::RegencyEnded { player: seat };
    };
    let candidate = chosen.unwrap_or(match realm.heir {
        Some(Candidate::Council) | None => Candidate::Nephew,
        Some(named) => named,
    });
    let successor = realm.candidate_name(seat, candidate);
    let years = realm.candidate_years(settings, moment, candidate).unwrap_or_default();
    let ruler = std::mem::replace(
        &mut realm.ruler,
        Ruler {
            name: successor.clone(),
            crowned: moment,
            crowned_years: years,
        },
    );
    realm.generation = realm.generation.saturating_add(1);
    realm.heir = None;
    realm.regency_until = (years < settings.value(Param::HousesMajorityYears, moment))
        .then(|| GameMs(moment.0.saturating_add(settings.value(Param::HousesRegencyMs, moment))));
    for side in &falling {
        realm.seceded.insert(side.place, side.follows);
    }
    HouseEvent::Succeeded {
        player: seat,
        ruler: ruler.name,
        successor,
        danger: peril.value,
        seceded: falling.iter().map(|side| side.place).collect(),
        regency_until: realm.regency_until,
    }
}

fn clamp_standing(settings: &Settings, standing: i64, moment: GameMs) -> i64 {
    standing.clamp(0, settings.value(Param::HousesStandingMax, moment))
}

fn shift(settings: &Settings, moment: GameMs, relation: &mut Relation, param: Param, raise: bool) {
    let change = settings.value(param, moment);
    let next = if raise {
        relation.standing.saturating_add(change)
    } else {
        relation.standing.saturating_sub(change)
    };
    relation.standing = clamp_standing(settings, next, moment);
}

/// Applies a command of the houses at `moment`.
///
/// # Errors
///
/// Refuses what the rules do not allow.
pub fn apply(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    command: &HouseCommand,
) -> Result<Vec<HouseEvent>, HouseRefusal> {
    world.houses.quiet.forget_realm(command.player());
    match command {
        HouseCommand::Deal { player, house, deal } => make_deal(world, settings, moment, *player, *house, *deal),
        HouseCommand::Answer { player, house, agree } => answer(world, settings, moment, *player, *house, *agree),
        HouseCommand::NameHeir { player, candidate } => name_heir(world, settings, moment, *player, *candidate),
        HouseCommand::Reunite { player, reunion } => reunite(world, settings, moment, *player, *reunion),
    }
}

fn relation_of(world: &mut World, player: PlayerId, house: HouseId) -> Result<&mut Relation, HouseRefusal> {
    world
        .houses
        .realms
        .get_mut(&player)
        .and_then(|realm| realm.houses.get_mut(&house))
        .ok_or(HouseRefusal::Unknown)
}

fn pay_adamant(world: &mut World, player: PlayerId, adamant: i64) -> Result<(), HouseRefusal> {
    let home = capital(world, player).ok_or(HouseRefusal::CannotPay(adamant))?;
    let planet = world
        .universe
        .planets
        .get_mut(&home)
        .ok_or(HouseRefusal::CannotPay(adamant))?;
    let stock = planet.stock.entry(Good::Adamant).or_default();
    if *stock < adamant {
        return Err(HouseRefusal::CannotPay(adamant));
    }
    *stock -= adamant;
    Ok(())
}

fn make_deal(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    house: HouseId,
    deal: Deal,
) -> Result<Vec<HouseEvent>, HouseRefusal> {
    let value = |param| settings.value(param, moment);
    let relation = relation_of(world, player, house)?;
    if !Deal::open_to(relation).contains(&deal) {
        return Err(HouseRefusal::NotOpen);
    }
    let mut accepted = true;
    let mut gain = 0;
    match deal {
        Deal::Greet => {
            relation.greeted = true;
            shift(settings, moment, relation, Param::HousesGreetGain, true);
        }
        Deal::Hear => relation.greeted = true,
        Deal::Rebuff => {
            relation.greeted = true;
            shift(settings, moment, relation, Param::HousesRebuffLoss, false);
        }
        Deal::Fief => {
            if relation.standing >= value(Param::HousesFiefMinStanding) {
                relation.stance = Stance::Vassal;
                relation.last_tribute = moment;
                shift(settings, moment, relation, Param::HousesFiefGain, true);
            } else {
                accepted = false;
                shift(settings, moment, relation, Param::HousesFiefRefusedLoss, false);
            }
        }
        Deal::Marriage => {
            if relation.standing >= value(Param::HousesMarriageMinStanding) {
                relation.stance = Stance::Ally;
            } else {
                accepted = false;
            }
            shift(settings, moment, relation, Param::HousesMarriageGain, true);
        }
        Deal::Tribute => {
            gain = value(Param::HousesTributeDemandAdamant);
            shift(settings, moment, relation, Param::HousesTributeDemandLoss, false);
        }
        Deal::Grant => {
            if house.claims() {
                relation.claim = None;
            }
            shift(settings, moment, relation, Param::HousesGrantGain, true);
        }
        Deal::Seat => {
            relation.council_seat = true;
            shift(settings, moment, relation, Param::HousesSeatGain, true);
        }
        Deal::Levy => {
            relation.levied = true;
            shift(settings, moment, relation, Param::HousesLevyLoss, false);
        }
        Deal::Release => {
            relation.stance = Stance::Neutral;
            relation.levied = false;
            shift(settings, moment, relation, Param::HousesReleaseGain, true);
        }
        Deal::Pact => shift(settings, moment, relation, Param::HousesPactGain, true),
    }
    let standing = relation.standing;
    let stance = relation.stance;
    if deal == Deal::Rebuff
        && let Some(realm) = world.houses.realms.get_mut(&player)
    {
        for (other, relation) in &mut realm.houses {
            if *other != house {
                shift(settings, moment, relation, Param::HousesRebuffOthersLoss, false);
            }
        }
    }
    if gain != 0
        && let Some(planet) = capital(world, player).and_then(|place| world.universe.planets.get_mut(&place))
    {
        let stock = planet.stock.entry(Good::Adamant).or_default();
        *stock = stock.saturating_add(gain);
    }
    Ok(vec![HouseEvent::Dealt {
        player,
        house,
        deal,
        accepted,
        standing,
        stance,
    }])
}

fn answer(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    house: HouseId,
    agree: bool,
) -> Result<Vec<HouseEvent>, HouseRefusal> {
    let relation = relation_of(world, player, house)?;
    if relation.plea.take().is_none() {
        return Err(HouseRefusal::NoPlea);
    }
    relation.last_plea = moment;
    if agree {
        shift(settings, moment, relation, Param::HousesPleaYesGain, true);
    } else {
        shift(settings, moment, relation, Param::HousesPleaNoLoss, false);
    }
    Ok(vec![HouseEvent::Answered { player, house, agree }])
}

fn name_heir(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    candidate: Candidate,
) -> Result<Vec<HouseEvent>, HouseRefusal> {
    if crate::republic::elects_ruler(world, player) {
        return Err(HouseRefusal::Republic);
    }
    let realm = world.houses.realms.get_mut(&player).ok_or(HouseRefusal::Unknown)?;
    if realm.heir == Some(candidate) {
        return Err(HouseRefusal::AlreadyNamed);
    }
    realm.heir = Some(candidate);
    if candidate != Candidate::Council {
        // §90: a will passes over the houses with a claim; they remember it.
        for (house, relation) in &mut realm.houses {
            if house.claims() && relation.greeted && relation.stance != Stance::Ally {
                shift(settings, moment, relation, Param::HousesWillPassedLoss, false);
            }
        }
    }
    Ok(vec![HouseEvent::HeirNamed { player, candidate }])
}

fn reunite(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    reunion: Reunion,
) -> Result<Vec<HouseEvent>, HouseRefusal> {
    let realm = world.houses.realms.get(&player).ok_or(HouseRefusal::Unknown)?;
    if realm.seceded.is_empty() {
        return Err(HouseRefusal::NotSplit);
    }
    let rival = claimant(realm);
    match reunion {
        Reunion::Voice => {}
        Reunion::Contract => {
            let house = rival.ok_or(HouseRefusal::NoClaimant)?;
            let relation = relation_of(world, player, house)?;
            relation.stance = Stance::Ally;
            shift(settings, moment, relation, Param::HousesContractGain, true);
        }
        Reunion::Force => {
            let cost = crate::pricing::price(world, settings, moment, player, Param::HousesForceAdamant);
            pay_adamant(world, player, cost)?;
            if let Some(realm) = world.houses.realms.get_mut(&player) {
                for relation in realm.houses.values_mut() {
                    shift(settings, moment, relation, Param::HousesForceLoss, false);
                }
            }
        }
    }
    let realm = world.houses.realms.get_mut(&player).ok_or(HouseRefusal::Unknown)?;
    let worlds: Vec<Place> = std::mem::take(&mut realm.seceded).into_keys().collect();
    if reunion == Reunion::Voice {
        // §76: the citizens were heard; every world that comes back remembers.
        let weight = settings.value(Param::HousesVoiceWeight, moment);
        for place in &worlds {
            crate::politics::remember(world, settings, *place, crate::politics::Cause::Heeded, weight, moment);
        }
    }
    Ok(vec![HouseEvent::Reunited {
        player,
        reunion,
        worlds,
    }])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    /// Sets the lasting base of the mood at `place` so that it reads `target`.
    fn feel_as(world: &mut World, settings: &Settings, place: Place, target: i64) {
        let now = crate::politics::mood(world, settings, GameMs(0), place);
        let polity = world.politics.make_mut().worlds.entry(place).or_default();
        let base = polity
            .base
            .unwrap_or_else(|| settings.value(Param::PoliticsBaseMood, GameMs(0)));
        polity.base = Some(base + target - now);
    }

    const HOUR: i64 = 3_600_000;

    fn founded() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        (world, settings)
    }

    fn houses(world: &mut World, settings: &Settings, moment: i64, command: HouseCommand) -> Vec<EventKind> {
        world
            .apply(settings, GameMs(moment), &Command::Houses(command))
            .unwrap()
            .into_iter()
            .map(|event| event.kind)
            .collect()
    }

    #[test]
    fn a_realm_meets_the_houses_one_after_another() {
        let (mut world, settings) = founded();
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        let every = settings.value(Param::HousesMeetEveryMs, GameMs(0));
        let events = settle(&mut world, &settings, GameMs(first + every));
        let met: Vec<HouseId> = events
            .iter()
            .filter_map(|(_, kind)| match kind {
                EventKind::Houses(HouseEvent::Appeared { house, .. }) => Some(*house),
                _ => None,
            })
            .collect();
        assert_eq!(met, [HouseId::Veyr, HouseId::Askar]);
        let realm = &world.houses.realms[&PlayerId(1)];
        assert!(!realm.houses[&HouseId::Askar].greeted);
        assert_eq!(realm.houses[&HouseId::Askar].stance, Stance::Vassal);
        assert!(
            settle(&mut world, &settings, GameMs(first + every)).is_empty(),
            "settled once"
        );
    }

    #[test]
    fn a_world_of_the_earlier_form_still_loads() {
        let (mut world, settings) = founded();
        settle(&mut world, &settings, GameMs(0));
        let mut stored = serde_json::to_value(&world.houses).unwrap();
        stored["quiet"] = serde_json::json!([GameMs(1), 1, settings.version()]);
        let loaded: Houses = serde_json::from_value(stored).unwrap();
        assert_eq!(loaded.realms, world.houses.realms);
        assert_eq!(loaded.quiet, world.houses.quiet);
    }

    #[test]
    fn quiet_realms_are_skipped_until_something_is_due() {
        let (mut world, mut settings) = founded();
        let seat = PlayerId(1);
        let other = PlayerId(1 + 1);
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        let version = settings.version();
        assert!(!world.houses.quiet.holds(seat, GameMs(0), version), "nothing found yet");
        assert_eq!(settle(&mut world, &settings, GameMs(first - 1)).len(), 0);
        assert!(world.houses.quiet.holds(seat, GameMs(first - 1), version));
        assert!(!world.houses.quiet.holds(seat, GameMs(first), version));
        assert!(!world.houses.quiet.holds(other, GameMs(0), version), "another realm");
        assert!(
            !world.houses.quiet.holds(seat, GameMs(0), version + 1),
            "other settings"
        );
        let earlier = first / (1 + 1);
        settings
            .change(Param::HousesMeetFirstMs, earlier, GameMs(0), false)
            .unwrap();
        let met = settle(&mut world, &settings, GameMs(earlier));
        assert!(
            matches!(met[..], [(_, EventKind::Houses(HouseEvent::Appeared { .. }))]),
            "a changed number walks the realms again: {met:?}"
        );
        world.houses.quiet.forget_realm(other);
        assert!(world.houses.quiet.holds(seat, GameMs(earlier), settings.version()));
        world.houses.quiet.forget_realm(seat);
        assert!(!world.houses.quiet.holds(seat, GameMs(earlier), settings.version()));
        settle(&mut world, &settings, GameMs(earlier));
        world.houses.quiet.forget();
        assert!(!world.houses.quiet.holds(seat, GameMs(0), settings.version()));
    }

    #[test]
    fn a_command_wakes_only_its_own_realm() {
        let (mut world, settings) = founded();
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Join {
                    name: "Mira".to_owned(),
                },
            )
            .unwrap();
        let (seat, other) = (PlayerId(1), PlayerId(1 + 1));
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        let moment = GameMs(first - 1);
        settle(&mut world, &settings, moment);
        let refused = apply(
            &mut world,
            &settings,
            moment,
            &HouseCommand::Answer {
                player: seat,
                house: HouseId::Askar,
                agree: true,
            },
        );
        assert!(refused.is_err(), "no envoys yet");
        assert!(!world.houses.quiet.holds(seat, moment, settings.version()));
        assert!(world.houses.quiet.holds(other, moment, settings.version()));
    }

    #[test]
    fn envoys_wait_and_leave_offended() {
        let (mut world, settings) = founded();
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        let events = houses(
            &mut world,
            &settings,
            first,
            HouseCommand::Deal {
                player: PlayerId(1),
                house: HouseId::Veyr,
                deal: Deal::Greet,
            },
        );
        assert!(matches!(events[0], EventKind::Houses(HouseEvent::Appeared { .. })));
        let greeted = world.houses.realms[&PlayerId(1)].houses[&HouseId::Veyr].standing;
        let every = settings.value(Param::HousesPleaEveryMs, GameMs(0));
        let wait = settings.value(Param::HousesPleaDeadlineMs, GameMs(0));
        let events = settle(&mut world, &settings, GameMs(first + every + wait));
        assert!(
            events
                .iter()
                .any(|(_, kind)| matches!(kind, EventKind::Houses(HouseEvent::Lapsed { .. })))
        );
        let after = world.houses.realms[&PlayerId(1)].houses[&HouseId::Veyr].standing;
        assert_eq!(after, greeted - settings.value(Param::HousesPleaLapseLoss, GameMs(0)));
    }

    #[test]
    fn an_answer_moves_the_standing() {
        let (mut world, settings) = founded();
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        let every = settings.value(Param::HousesPleaEveryMs, GameMs(0));
        houses(
            &mut world,
            &settings,
            first,
            HouseCommand::Deal {
                player: PlayerId(1),
                house: HouseId::Veyr,
                deal: Deal::Hear,
            },
        );
        let before = world.houses.realms[&PlayerId(1)].houses[&HouseId::Veyr].standing;
        let events = houses(
            &mut world,
            &settings,
            first + every + HOUR,
            HouseCommand::Answer {
                player: PlayerId(1),
                house: HouseId::Veyr,
                agree: true,
            },
        );
        assert!(
            events
                .iter()
                .any(|kind| matches!(kind, EventKind::Houses(HouseEvent::Answered { agree: true, .. })))
        );
        assert_eq!(
            world.houses.realms[&PlayerId(1)].houses[&HouseId::Veyr].standing,
            before + settings.value(Param::HousesPleaYesGain, GameMs(0))
        );
        let refused = world.apply(
            &settings,
            GameMs(first + every + HOUR),
            &Command::Houses(HouseCommand::Answer {
                player: PlayerId(1),
                house: HouseId::Veyr,
                agree: false,
            }),
        );
        assert!(refused.is_err(), "nobody waits any more");
    }

    #[test]
    fn a_fief_needs_respect() {
        let (mut world, settings) = founded();
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        settle(&mut world, &settings, GameMs(first));
        let relation = world
            .houses
            .realms
            .get_mut(&PlayerId(1))
            .unwrap()
            .houses
            .get_mut(&HouseId::Veyr)
            .unwrap();
        relation.greeted = true;
        relation.standing = settings.value(Param::HousesFiefMinStanding, GameMs(0)) - 1;
        let refused = houses(
            &mut world,
            &settings,
            first,
            HouseCommand::Deal {
                player: PlayerId(1),
                house: HouseId::Veyr,
                deal: Deal::Fief,
            },
        );
        assert!(matches!(
            refused[0],
            EventKind::Houses(HouseEvent::Dealt {
                accepted: false,
                stance: Stance::Rival,
                ..
            })
        ));
    }

    #[test]
    fn the_open_succession_is_the_first_danger_and_a_will_closes_it() {
        let (mut world, settings) = founded();
        settle(&mut world, &settings, GameMs(0));
        let open = danger(&world, &settings, GameMs(0), PlayerId(1));
        assert_eq!(open.value, settings.value(Param::HousesDangerOpen, GameMs(0)));
        assert_eq!(open.reasons, ["Die Thronfolge ist offen"]);
        houses(
            &mut world,
            &settings,
            HOUR,
            HouseCommand::NameHeir {
                player: PlayerId(1),
                candidate: Candidate::Daughter,
            },
        );
        assert_eq!(danger(&world, &settings, GameMs(HOUR), PlayerId(1)).value, 0);
    }

    #[test]
    fn the_ruler_dies_and_the_heir_follows_with_a_regency() {
        let (mut world, settings) = founded();
        houses(
            &mut world,
            &settings,
            HOUR,
            HouseCommand::NameHeir {
                player: PlayerId(1),
                candidate: Candidate::Daughter,
            },
        );
        let realm = &world.houses.realms[&PlayerId(1)];
        let dies = realm.death(&settings);
        assert_eq!(realm.candidate_name(PlayerId(1), Candidate::Daughter), "Ilse Vael");
        let events = settle(&mut world, &settings, dies);
        let Some((
            _,
            EventKind::Houses(HouseEvent::Succeeded {
                successor,
                regency_until,
                seceded,
                ..
            }),
        )) = events.last()
        else {
            panic!("no succession: {events:?}")
        };
        assert_eq!(successor, "Ilse Vael");
        assert_eq!(seceded, &Vec::<Place>::new());
        let years = settings.value(Param::HousesDaughterYears, GameMs(0))
            + (dies.0 / settings.value(Param::HousesYearMs, GameMs(0)));
        assert_eq!(
            regency_until.is_some(),
            years < settings.value(Param::HousesMajorityYears, GameMs(0))
        );
        let realm = &world.houses.realms[&PlayerId(1)];
        assert_eq!(realm.generation, 1);
        assert!(realm.heir.is_none(), "the next succession is open again");
        assert!(realm.death(&settings) > dies);
    }

    #[test]
    fn a_split_needs_discontent_and_ends_by_a_way_back() {
        let (mut world, settings) = founded();
        settle(&mut world, &settings, GameMs(0));
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let other = *world
            .universe
            .planets
            .keys()
            .find(|place| world.universe.planets[place].owner.is_none())
            .unwrap();
        world.universe.grant(other, Some(PlayerId(1)));
        // nobody discontent: no world falls even at the highest danger
        let dies = world.houses.realms[&PlayerId(1)].death(&settings);
        let events = settle(&mut world, &settings, dies);
        assert!(matches!(
            events.last(),
            Some((_, EventKind::Houses(HouseEvent::Succeeded { seceded, .. }))) if seceded.is_empty()
        ));
        // a split set by hand delivers nothing and ends with a voice for the citizens
        world
            .houses
            .realms
            .get_mut(&PlayerId(1))
            .unwrap()
            .seceded
            .insert(other, Some(HouseId::Nekh));
        assert!(world.houses.is_lost(Some(PlayerId(1)), other));
        assert!(!world.houses.is_lost(Some(PlayerId(1)), capital));
        let back = houses(
            &mut world,
            &settings,
            dies.0,
            HouseCommand::Reunite {
                player: PlayerId(1),
                reunion: Reunion::Voice,
            },
        );
        assert!(matches!(
            &back[0],
            EventKind::Houses(HouseEvent::Reunited { worlds, .. }) if worlds == &[other]
        ));
        assert!(world.houses.realms[&PlayerId(1)].seceded.is_empty());
    }

    #[test]
    fn texts_of_houses_deals_and_candidates() {
        let houses: Vec<String> = HouseId::ALL
            .iter()
            .map(|house| {
                format!(
                    "{}|{}|{}|{}|{}",
                    house.name(),
                    house.leader(),
                    house.description(),
                    house.wish(),
                    house.claims()
                )
            })
            .collect();
        assert_eq!(
            houses[0],
            "Haus Veyr|Matriarchin Odalys Veyr|Ein altes Handelshaus. Es hält die Tore seines Systems und lebt vom Zoll.|Zollfreiheit für ihre Frachter in deinem Raum|false"
        );
        assert_eq!(
            houses.iter().map(|line| line.ends_with("true")).collect::<Vec<_>>(),
            [false, true, false, true, false]
        );
        assert_eq!(Deal::Greet.label(), "Gesandte empfangen");
        assert_eq!(
            format!(
                "{}|{}|{}",
                Candidate::Daughter.role(),
                Candidate::Daughter.gain(),
                Candidate::Daughter.price()
            ),
            "Tochter · Feldherrin|Ein Feldherr: stärkere Flotten|Das Volk fürchtet sie; wer übergangen wird, merkt es sich"
        );
        let mut realm = Realm::founded(&Settings::defaults(), GameMs(0), PlayerId(1));
        realm.generation = 10;
        assert_eq!(realm.candidate_name(PlayerId(1), Candidate::Daughter), "Tamsin Vael");
    }

    #[test]
    fn ages_count_whole_years_since_the_crowning() {
        let settings = Settings::defaults();
        let year = settings.value(Param::HousesYearMs, GameMs(0));
        let mut realm = Realm::founded(&settings, GameMs(0), PlayerId(1));
        realm.ruler.crowned = GameMs(year * 2);
        let start = realm.ruler.crowned_years;
        assert_eq!(realm.ruler_years(&settings, GameMs(year * 5)), start + 3);
        assert_eq!(realm.ruler_years(&settings, GameMs(year)), start, "never younger");
        let (world, _) = founded();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        assert_eq!(
            mood(&world, &settings, GameMs(0), capital),
            crate::politics::mood(&world, &settings, GameMs(0), capital)
        );
    }

    /// A realm with a capital and six more worlds, the houses met and greeted
    /// as given: (house, stance, standing, greeted).
    fn court(relations: &[(HouseId, Stance, i64, bool)]) -> (World, Settings, Vec<Place>) {
        let (mut world, settings) = founded();
        let free: Vec<Place> = world
            .universe
            .planets
            .iter()
            .filter(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .take(6)
            .collect();
        for place in &free {
            world.universe.grant(*place, Some(PlayerId(1)));
        }
        settle(&mut world, &settings, GameMs(0));
        let realm = world.houses.realms.get_mut(&PlayerId(1)).unwrap();
        realm.heir = Some(Candidate::Daughter);
        realm.seceded.insert(free[5], None);
        for (house, stance, standing, greeted) in relations {
            realm.houses.insert(
                *house,
                Relation {
                    appeared: GameMs(0),
                    greeted: *greeted,
                    stance: *stance,
                    standing: *standing,
                    claim: None,
                    plea: None,
                    last_plea: GameMs(0),
                    last_tribute: GameMs(0),
                    council_seat: false,
                    levied: false,
                },
            );
        }
        (world, settings, free)
    }

    #[test]
    fn sides_follow_the_mood_and_the_claim() {
        let (mut world, settings, free) = court(&[
            (HouseId::Nekh, Stance::Rival, 20, true),
            (HouseId::Askar, Stance::Vassal, 45, true),
        ]);
        world
            .houses
            .realms
            .get_mut(&PlayerId(1))
            .unwrap()
            .houses
            .get_mut(&HouseId::Nekh)
            .unwrap()
            .claim = Some(free[2]);
        let loyal = settings.value(Param::HousesMoodLoyal, GameMs(0));
        let follow = settings.value(Param::HousesMoodFollowClaimant, GameMs(0));
        let moods = [loyal - 1, follow - 1, loyal, follow, loyal + 1, 0];
        let feel = |place: Place| moods[free.iter().position(|other| *other == place).unwrap()];
        let sides = sides_by(&world, &settings, GameMs(0), PlayerId(1), &feel);
        let seen: Vec<(Place, bool, Option<HouseId>)> = sides
            .iter()
            .map(|side| (side.place, side.falls, side.follows))
            .collect();
        let mut wanted = vec![
            (free[0], true, None),
            (free[1], true, Some(HouseId::Nekh)),
            (free[2], false, None),
            (free[3], true, None),
            (free[4], false, None),
        ];
        wanted.sort();
        let mut seen = seen;
        seen.sort();
        assert_eq!(seen, wanted, "neither the capital nor a lost world takes a side");
        let low = settings.value(Param::HousesDangerLowWorld, GameMs(0));
        let claim = settings.value(Param::HousesDangerClaim, GameMs(0));
        let peril = danger_by(&world, &settings, GameMs(0), PlayerId(1), &feel);
        assert_eq!(peril.value, low * 3 + claim);
        assert_eq!(peril.level, Alarm::Dispute);
        assert!(peril.reasons[0].ends_with("murren"), "{:?}", peril.reasons);
        assert_eq!(
            peril.reasons[1],
            format!("Dynastie Nekh-Amun erhebt Anspruch auf {}", world_name(&world, free[2]))
        );
        assert_eq!(peril.reasons.len(), 2);
    }

    #[test]
    fn danger_counts_claims_doubts_and_murmurs() {
        let loyal_all = |settings: &Settings| settings.value(Param::HousesMoodLoyal, GameMs(0));
        let measure = |relations: &[(HouseId, Stance, i64, bool)], falling: usize| {
            let (world, settings, free) = court(relations);
            let loyal = loyal_all(&settings);
            let feel = |place: Place| {
                if free.iter().position(|other| *other == place).unwrap() < falling {
                    loyal - 1
                } else {
                    loyal
                }
            };
            danger_by(&world, &settings, GameMs(0), PlayerId(1), &feel)
        };
        let settings = Settings::defaults();
        let low = settings.value(Param::HousesDangerLowWorld, GameMs(0));
        let claim = settings.value(Param::HousesDangerClaim, GameMs(0));
        let doubt = settings.value(Param::HousesDangerVassal, GameMs(0));
        let calm = measure(
            &[
                (HouseId::Nekh, Stance::Rival, 0, false),
                (HouseId::Askar, Stance::Vassal, 45, true),
                (HouseId::Thal, Stance::Neutral, 10, true),
                (HouseId::Veyr, Stance::Ally, 0, true),
            ],
            0,
        );
        assert_eq!((calm.value, calm.level, calm.reasons.len()), (0, Alarm::Calm, 0));
        let sworn = measure(&[(HouseId::Askar, Stance::Vassal, 35, true)], 1);
        assert_eq!((sworn.value, sworn.level), (low + claim, Alarm::Talk));
        assert!(sworn.reasons[0].ends_with("murrt"), "{:?}", sworn.reasons);
        assert_eq!(sworn.reasons[1], "Glutsippe Askar erhebt Anspruch auf deine Krone");
        let doubting = measure(&[(HouseId::Askar, Stance::Vassal, 34, true)], 0);
        assert_eq!(doubting.value, claim + doubt);
        assert_eq!(doubting.reasons[1], "Glutsippe Askar zweifelt an seinem Eid");
        let allied = measure(&[(HouseId::Nekh, Stance::Ally, 0, true)], 0);
        assert_eq!(allied.value, 0);
        let rival = measure(&[(HouseId::Nekh, Stance::Rival, 44, true)], 0);
        assert_eq!(
            rival.value, claim,
            "a rival short of respect claims, a vassal oath does not apply"
        );
    }

    #[test]
    fn a_claim_falls_on_the_newest_world_beside_the_capital_and_envoys_come_on_time() {
        let (mut world, settings) = founded();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let other = *world
            .universe
            .planets
            .keys()
            .find(|place| world.universe.planets[place].owner.is_none() && **place < capital)
            .unwrap();
        world.universe.grant(other, Some(PlayerId(1)));
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        let every = settings.value(Param::HousesMeetEveryMs, GameMs(0));
        settle(&mut world, &settings, GameMs(first + every));
        let realm = &world.houses.realms[&PlayerId(1)];
        assert_eq!(realm.houses[&HouseId::Askar].claim, Some(other));
        assert_eq!(world_name(&world, other), world.universe.planets[&other].name);
        houses(
            &mut world,
            &settings,
            first + every,
            HouseCommand::Deal {
                player: PlayerId(1),
                house: HouseId::Askar,
                deal: Deal::Greet,
            },
        );
        let asked = settings.value(Param::HousesPleaEveryMs, GameMs(0));
        let events = settle(&mut world, &settings, GameMs(first + every + asked));
        assert!(
            events
                .iter()
                .any(|(_, kind)| matches!(kind, EventKind::Houses(HouseEvent::Pleaded { .. }))),
            "{events:?}"
        );
    }

    #[test]
    fn a_will_passes_over_the_claiming_houses_that_were_met() {
        let will = Settings::defaults().value(Param::HousesWillPassedLoss, GameMs(0));
        let name = |relations: &[(HouseId, Stance, i64, bool)], candidate: Candidate| {
            let (mut world, settings, _) = court(relations);
            world.houses.realms.get_mut(&PlayerId(1)).unwrap().heir = None;
            world.houses.quiet.forget();
            world
                .apply(
                    &settings,
                    GameMs(0),
                    &Command::Houses(HouseCommand::NameHeir {
                        player: PlayerId(1),
                        candidate,
                    }),
                )
                .unwrap();
            let realm = &world.houses.realms[&PlayerId(1)];
            relations
                .iter()
                .map(|(house, ..)| realm.houses[house].standing)
                .collect::<Vec<_>>()
        };
        let met = [
            (HouseId::Nekh, Stance::Rival, 30, true),
            (HouseId::Askar, Stance::Vassal, 30, false),
            (HouseId::Thal, Stance::Neutral, 30, true),
        ];
        assert_eq!(name(&met, Candidate::Daughter), [30 - will, 30, 30]);
        assert_eq!(name(&met, Candidate::Council), [30, 30, 30], "the council is no will");
        let allied = [(HouseId::Askar, Stance::Ally, 30, true)];
        assert_eq!(name(&allied, Candidate::Nephew), [30]);
    }

    #[test]
    fn a_minor_heir_gets_a_regency_and_discontent_splits_the_realm() {
        let crowned = |heir_years: i64, start_mood: i64, heir: Option<Candidate>| {
            let mut settings = Settings::defaults();
            let start = settings.value(Param::HousesRulerYearsStart, GameMs(0));
            let majority = settings.value(Param::HousesMajorityYears, GameMs(0));
            for (param, value) in [
                (Param::HousesLifespanYears, start + 1),
                (Param::HousesNephewYears, majority + heir_years - 1),
            ] {
                settings.change(param, value, GameMs(0), false).unwrap();
            }
            let mut world = World::default();
            world
                .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
                .unwrap();
            let free: Vec<Place> = world
                .universe
                .planets
                .iter()
                .filter(|(_, planet)| planet.owner.is_none())
                .map(|(place, _)| *place)
                .take(2)
                .collect();
            for place in &free {
                world.universe.grant(*place, Some(PlayerId(1)));
                feel_as(&mut world, &settings, *place, start_mood);
            }
            settle(&mut world, &settings, GameMs(0));
            world.houses.realms.get_mut(&PlayerId(1)).unwrap().heir = heir;
            world.houses.quiet.forget();
            let year = settings.value(Param::HousesYearMs, GameMs(0));
            settle(&mut world, &settings, GameMs(year));
            world.houses.realms.remove(&PlayerId(1)).unwrap()
        };
        let loyal = Settings::defaults().value(Param::HousesMoodLoyal, GameMs(0));
        // the ruler dies after a year; the nephew is then `majority + heir_years`
        assert!(crowned(0, loyal, None).regency_until.is_none(), "of age at once");
        assert!(crowned(1, loyal, None).regency_until.is_none());
        assert!(crowned(-1, loyal, None).regency_until.is_some(), "a year short");
        let split = crowned(1, loyal - 1, None);
        assert_eq!(
            split.seceded.len(),
            2,
            "open succession and two murmuring worlds: a dispute"
        );
        let calm = crowned(1, loyal - 1, Some(Candidate::Daughter));
        assert!(calm.seceded.is_empty(), "a named heir keeps the danger low");
    }

    #[test]
    fn a_ruler_past_the_lifespan_reigns_on() {
        let mut settings = Settings::defaults();
        let start = settings.value(Param::HousesRulerYearsStart, GameMs(0));
        settings
            .change(Param::HousesLifespanYears, start, GameMs(0), false)
            .unwrap();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let year = settings.value(Param::HousesYearMs, GameMs(0));
        settle(&mut world, &settings, GameMs(year));
        assert_eq!(world.houses.realms[&PlayerId(1)].generation, 0);
    }

    #[test]
    fn regency_ends_on_time() {
        let (mut world, settings) = founded();
        settle(&mut world, &settings, GameMs(0));
        world.houses.realms.get_mut(&PlayerId(1)).unwrap().regency_until = Some(GameMs(HOUR));
        world.houses.quiet.forget();
        assert_eq!(settle(&mut world, &settings, GameMs(0)).len(), 0);
        let ended = settle(&mut world, &settings, GameMs(HOUR));
        assert!(
            matches!(ended[..], [(_, EventKind::Houses(HouseEvent::RegencyEnded { .. }))]),
            "{ended:?}"
        );
    }

    #[test]
    fn a_lost_world_produces_nothing_for_the_realm() {
        let (mut world, settings) = founded();
        settle(&mut world, &settings, GameMs(0));
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let later = GameMs(HOUR);
        let produced = world.as_of(&settings, later).universe.planets[&capital].stock.clone();
        assert_ne!(produced, world.universe.planets[&capital].stock, "the capital produces");
        world
            .houses
            .realms
            .get_mut(&PlayerId(1))
            .unwrap()
            .seceded
            .insert(capital, None);
        let before = world.universe.planets[&capital].stock.clone();
        assert_eq!(world.as_of(&settings, later).universe.planets[&capital].stock, before);
        let command = Command::Houses(HouseCommand::NameHeir {
            player: PlayerId(1),
            candidate: Candidate::Council,
        });
        assert_eq!(command.system(), Some(crate::system::System::Succession));
    }

    #[test]
    fn codes_read_back() {
        for house in HouseId::ALL {
            assert_eq!(HouseId::from_code(house.code()), Some(*house));
        }
        for deal in Deal::ALL {
            assert_eq!(Deal::from_code(deal.code()), Some(*deal));
        }
        for candidate in Candidate::ALL {
            assert_eq!(Candidate::from_code(candidate.code()), Some(*candidate));
        }
        for reunion in Reunion::ALL {
            assert_eq!(Reunion::from_code(reunion.code()), Some(*reunion));
        }
        assert_eq!(HouseId::from_code("bund"), Some(HouseId::Bund));
        assert_eq!(HouseId::from_code("x"), None);
    }

    fn greeted(world: &mut World, settings: &Settings, house: HouseId, stance: Stance, standing: i64) {
        settle(world, settings, GameMs(0));
        world.houses.realms.get_mut(&PlayerId(1)).unwrap().houses.insert(
            house,
            Relation {
                appeared: GameMs(0),
                greeted: true,
                stance,
                standing,
                claim: None,
                plea: None,
                last_plea: GameMs(0),
                last_tribute: GameMs(0),
                council_seat: false,
                levied: false,
            },
        );
    }

    fn deal(
        world: &mut World,
        settings: &Settings,
        house: HouseId,
        deal: Deal,
    ) -> Result<Vec<Event>, crate::world::Refusal> {
        world.apply(
            settings,
            GameMs(0),
            &Command::Houses(HouseCommand::Deal {
                player: PlayerId(1),
                house,
                deal,
            }),
        )
    }

    fn relation(world: &World, house: HouseId) -> &Relation {
        &world.houses.realms[&PlayerId(1)].houses[&house]
    }

    use crate::world::Event;

    #[test]
    fn every_deal_moves_stance_standing_or_stock() {
        let (mut world, settings) = founded();
        let value = |param| settings.value(param, GameMs(0));
        greeted(&mut world, &settings, HouseId::Nekh, Stance::Rival, 50);
        deal(&mut world, &settings, HouseId::Nekh, Deal::Marriage).unwrap();
        assert_eq!(relation(&world, HouseId::Nekh).stance, Stance::Ally);
        assert!(
            deal(&mut world, &settings, HouseId::Nekh, Deal::Tribute).is_err(),
            "an ally gives no tribute"
        );
        greeted(&mut world, &settings, HouseId::Veyr, Stance::Rival, 50);
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let before = world.universe.planets[&capital].stock_of(Good::Adamant);
        deal(&mut world, &settings, HouseId::Veyr, Deal::Tribute).unwrap();
        assert_eq!(
            world.universe.planets[&capital].stock_of(Good::Adamant),
            before + value(Param::HousesTributeDemandAdamant)
        );
        deal(&mut world, &settings, HouseId::Veyr, Deal::Fief).unwrap();
        assert_eq!(
            relation(&world, HouseId::Veyr).stance,
            Stance::Rival,
            "too little respect after the tribute"
        );
        deal(&mut world, &settings, HouseId::Veyr, Deal::Grant).unwrap();
        greeted(&mut world, &settings, HouseId::Askar, Stance::Vassal, 50);
        deal(&mut world, &settings, HouseId::Askar, Deal::Seat).unwrap();
        assert!(relation(&world, HouseId::Askar).council_seat);
        deal(&mut world, &settings, HouseId::Askar, Deal::Levy).unwrap();
        assert!(relation(&world, HouseId::Askar).levied);
        assert!(
            deal(&mut world, &settings, HouseId::Askar, Deal::Levy).is_err(),
            "raised once"
        );
        let every = value(Param::HousesTributeEveryMs);
        let events = settle(&mut world, &settings, GameMs(every));
        let paid = events.iter().find_map(|(_, kind)| match kind {
            EventKind::Houses(HouseEvent::Tribute {
                adamant,
                house: HouseId::Askar,
                ..
            }) => Some(*adamant),
            _ => None,
        });
        let base = value(Param::HousesTributeAdamant);
        assert_eq!(
            paid,
            Some(base + base * value(Param::HousesLevyPermille) / crate::universe::PER_MILLE)
        );
        deal(&mut world, &settings, HouseId::Askar, Deal::Release).unwrap();
        assert_eq!(relation(&world, HouseId::Askar).stance, Stance::Neutral);
        deal(&mut world, &settings, HouseId::Askar, Deal::Pact).unwrap();
        greeted(&mut world, &settings, HouseId::Thal, Stance::Neutral, 50);
        deal(&mut world, &settings, HouseId::Thal, Deal::Fief).unwrap();
        assert_eq!(relation(&world, HouseId::Thal).stance, Stance::Vassal);
    }

    #[test]
    fn a_rebuff_is_told_to_every_house() {
        let (mut world, settings) = founded();
        greeted(&mut world, &settings, HouseId::Thal, Stance::Neutral, 50);
        settle(&mut world, &settings, GameMs(0));
        let first = settings.value(Param::HousesMeetFirstMs, GameMs(0));
        settle(&mut world, &settings, GameMs(first));
        world
            .apply(
                &settings,
                GameMs(first),
                &Command::Houses(HouseCommand::Deal {
                    player: PlayerId(1),
                    house: HouseId::Veyr,
                    deal: Deal::Rebuff,
                }),
            )
            .unwrap();
        assert_eq!(
            relation(&world, HouseId::Thal).standing,
            50 - settings.value(Param::HousesRebuffOthersLoss, GameMs(0))
        );
        assert!(Deal::open_to(relation(&world, HouseId::Veyr)).contains(&Deal::Fief));
    }

    #[test]
    fn a_contract_or_force_ends_a_split() {
        let (mut world, settings) = founded();
        greeted(&mut world, &settings, HouseId::Nekh, Stance::Rival, 10);
        let other: Place = "1:1:1".parse().unwrap();
        let split = |world: &mut World| {
            world
                .houses
                .realms
                .get_mut(&PlayerId(1))
                .unwrap()
                .seceded
                .insert(other, Some(HouseId::Nekh));
        };
        let reunite = |world: &mut World, reunion| {
            world.apply(
                &settings,
                GameMs(0),
                &Command::Houses(HouseCommand::Reunite {
                    player: PlayerId(1),
                    reunion,
                }),
            )
        };
        assert!(reunite(&mut world, Reunion::Voice).is_err(), "nothing split yet");
        split(&mut world);
        let untouched = crate::politics::mood(&world, &settings, GameMs(0), other);
        reunite(&mut world, Reunion::Contract).unwrap();
        assert_eq!(relation(&world, HouseId::Nekh).stance, Stance::Ally);
        assert_eq!(
            crate::politics::mood(&world, &settings, GameMs(0), other),
            untouched,
            "a contract asks nobody"
        );
        split(&mut world);
        assert!(reunite(&mut world, Reunion::Contract).is_err(), "no claimant left");
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Adamant, settings.value(Param::HousesForceAdamant, GameMs(0)));
        reunite(&mut world, Reunion::Force).unwrap();
        assert_eq!(world.universe.planets[&capital].stock[&Good::Adamant], 0);
        assert!(world.houses.realms[&PlayerId(1)].seceded.is_empty());
        split(&mut world);
        assert!(reunite(&mut world, Reunion::Force).is_err(), "the Adamant is spent");
        let feeling = |world: &World| crate::politics::mood(world, &settings, GameMs(0), other);
        let before = feeling(&world);
        reunite(&mut world, Reunion::Voice).unwrap();
        assert_eq!(
            feeling(&world),
            before + settings.value(Param::HousesVoiceWeight, GameMs(0)),
            "the citizens were heard"
        );
        assert!(world.houses.realms[&PlayerId(1)].seceded.is_empty());
    }

    #[test]
    fn a_regency_ends_and_a_council_choice_crowns_the_nephew() {
        let (mut world, settings) = founded();
        houses(
            &mut world,
            &settings,
            HOUR,
            HouseCommand::NameHeir {
                player: PlayerId(1),
                candidate: Candidate::Council,
            },
        );
        let refused = world.apply(
            &settings,
            GameMs(HOUR),
            &Command::Houses(HouseCommand::NameHeir {
                player: PlayerId(1),
                candidate: Candidate::Council,
            }),
        );
        assert!(refused.is_err());
        let dies = world.houses.realms[&PlayerId(1)].death(&settings);
        settle(&mut world, &settings, dies);
        let realm = &world.houses.realms[&PlayerId(1)];
        assert!(realm.ruler.name.starts_with("Corvin"), "{}", realm.ruler.name);
        world.houses.realms.get_mut(&PlayerId(1)).unwrap().regency_until = Some(GameMs(dies.0 + HOUR));
        world.houses.quiet.forget();
        let events = settle(&mut world, &settings, GameMs(dies.0 + HOUR));
        assert!(
            events
                .iter()
                .any(|(_, kind)| matches!(kind, EventKind::Houses(HouseEvent::RegencyEnded { .. })))
        );
        assert_eq!(Stance::Ally.plea().0, "bittet");
        assert_eq!(Stance::Neutral.label(), "neutral");
        for house in HouseId::ALL {
            assert!(!house.leader().is_empty() && !house.description().is_empty());
        }
        for candidate in Candidate::ALL {
            assert!(!candidate.gain().is_empty() && !candidate.price().is_empty());
        }
    }
}
