//! Politics: the mood of every world, the form of rule it lives under, its
//! traits and its memories, and the seat of the ruler (okf/features/politics.md).
//!
//! The mood of a world is a sum of visible reasons, as in the study (§4, §26):
//! a base value, the bonus of the seat of the ruler (§85), the fit of its form
//! of rule to the form of the seat world (§87), and every memory of what was
//! done to it, weighed by its traits and fading with time. Other systems read
//! the mood with [`mood`] and add to it only with [`remember`], never by
//! setting it.

pub mod court;
pub mod hunger;
pub mod laws;
pub mod orders;
pub mod sectors;

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

pub use court::{Advisor, Office, Standing};
pub use laws::{Enactment, Law, Temper};
pub use orders::{Answer, Deed, Measure, Order};
pub use sectors::{Focus, Sector};

use crate::universe::{PER_MILLE, Place};
use crate::world::{PlayerId, World};

/// The form of rule of a world (§3, §5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    /// „Volksherrschaft“: research and mood, war needs consent.
    People,
    /// „Ständerat“: trade, loyal advisors, slower orders.
    Estates,
    /// „Statthalter“: faster building, tribute stirs unrest.
    #[default]
    Governor,
    /// „Tyrannei“: no unrest, armament, less research.
    Tyranny,
    /// „Republik“: the houses choose the governor; a feast counts more (§91).
    Republic,
}

impl Form {
    /// Every form, in a fixed order.
    pub const ALL: &[Form] = &[
        Form::People,
        Form::Estates,
        Form::Governor,
        Form::Tyranny,
        Form::Republic,
    ];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Form::People => "Volksherrschaft",
            Form::Estates => "Ständerat",
            Form::Governor => "Statthalter",
            Form::Tyranny => "Tyrannei",
            Form::Republic => "Republik",
        }
    }

    /// The stable code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Form::People => "volk",
            Form::Estates => "stand",
            Form::Governor => "statt",
            Form::Tyranny => "tyr",
            Form::Republic => "rep",
        }
    }

    /// The form of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|form| form.code() == code)
    }

    /// The standing change of mood of a world under `self` while the seat
    /// world is under `seat` (§87, answers of 2026-12-10).
    #[must_use]
    pub fn fitness(self, seat: Form) -> Param {
        use Form::{Estates, Governor, People, Republic, Tyranny};
        match (self, seat) {
            (People, People) => Param::PoliticsFitPeoplePeople,
            (People, Estates) => Param::PoliticsFitPeopleEstates,
            (People, Governor) => Param::PoliticsFitPeopleGovernor,
            (People, Tyranny) => Param::PoliticsFitPeopleTyranny,
            (Estates, People) => Param::PoliticsFitEstatesPeople,
            (Estates, Estates) => Param::PoliticsFitEstatesEstates,
            (Estates, Governor) => Param::PoliticsFitEstatesGovernor,
            (Estates, Tyranny) => Param::PoliticsFitEstatesTyranny,
            (Governor, People) => Param::PoliticsFitGovernorPeople,
            (Governor, Estates) => Param::PoliticsFitGovernorEstates,
            (Governor, Governor) => Param::PoliticsFitGovernorGovernor,
            (Governor, Tyranny) => Param::PoliticsFitGovernorTyranny,
            (Tyranny, People) => Param::PoliticsFitTyrannyPeople,
            (Tyranny, Estates) => Param::PoliticsFitTyrannyEstates,
            (Tyranny, Governor) => Param::PoliticsFitTyrannyGovernor,
            (Tyranny, Tyranny) => Param::PoliticsFitTyrannyTyranny,
            (Republic, People) => Param::PoliticsFitRepublicPeople,
            (Republic, Estates) => Param::PoliticsFitRepublicEstates,
            (Republic, Governor) => Param::PoliticsFitRepublicGovernor,
            (Republic, Tyranny) => Param::PoliticsFitRepublicTyranny,
            (Republic, Republic) => Param::PoliticsFitRepublicRepublic,
            (People, Republic) => Param::PoliticsFitPeopleRepublic,
            (Estates, Republic) => Param::PoliticsFitEstatesRepublic,
            (Governor, Republic) => Param::PoliticsFitGovernorRepublic,
            (Tyranny, Republic) => Param::PoliticsFitTyrannyRepublic,
        }
    }
}

/// A trait of a world or a person (§4, §87). It weighs every memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Trait {
    /// „treu“
    Loyal,
    /// „furchtsam“
    Fearful,
    /// „pragmatisch“
    Pragmatic,
    /// „fromm“
    Pious,
    /// „kaufmännisch“
    Mercantile,
    /// „gründlich“
    Thorough,
    /// „stolz“
    Proud,
    /// „eitel“
    Vain,
    /// „trotzig“
    Defiant,
    /// „neidisch“
    Envious,
    /// „ehrgeizig“
    Ambitious,
    /// „freiheitsliebend“
    FreedomLoving,
}

impl Trait {
    /// Every trait, in a fixed order.
    pub const ALL: &[Trait] = &[
        Trait::Loyal,
        Trait::Fearful,
        Trait::Pragmatic,
        Trait::Pious,
        Trait::Mercantile,
        Trait::Thorough,
        Trait::Proud,
        Trait::Vain,
        Trait::Defiant,
        Trait::Envious,
        Trait::Ambitious,
        Trait::FreedomLoving,
    ];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Trait::Loyal => "treu",
            Trait::Fearful => "furchtsam",
            Trait::Pragmatic => "pragmatisch",
            Trait::Pious => "fromm",
            Trait::Mercantile => "kaufmännisch",
            Trait::Thorough => "gründlich",
            Trait::Proud => "stolz",
            Trait::Vain => "eitel",
            Trait::Defiant => "trotzig",
            Trait::Envious => "neidisch",
            Trait::Ambitious => "ehrgeizig",
            Trait::FreedomLoving => "freiheitsliebend",
        }
    }

    /// The weight of a memory with this trait, in ‰.
    #[must_use]
    pub fn weight(self) -> Param {
        match self {
            Trait::Loyal => Param::PoliticsTraitLoyal,
            Trait::Fearful => Param::PoliticsTraitFearful,
            Trait::Pragmatic => Param::PoliticsTraitPragmatic,
            Trait::Pious => Param::PoliticsTraitPious,
            Trait::Mercantile => Param::PoliticsTraitMercantile,
            Trait::Thorough => Param::PoliticsTraitThorough,
            Trait::Proud => Param::PoliticsTraitProud,
            Trait::Vain => Param::PoliticsTraitVain,
            Trait::Defiant => Param::PoliticsTraitDefiant,
            Trait::Envious => Param::PoliticsTraitEnvious,
            Trait::Ambitious => Param::PoliticsTraitAmbitious,
            Trait::FreedomLoving => Param::PoliticsTraitFreedomLoving,
        }
    }
}

/// Why a world remembers something. Every system that moves the mood names
/// its cause here, so the chronicle can say who did what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    /// A law was enacted or repealed.
    Law,
    /// The seat of the ruler moved.
    Seat,
    /// The ruler heeded the people (houses, §76).
    Heeded,
    /// The system of the world is contested (influence, §83).
    Contested,
    /// Unrest was put down by force.
    PutDown,
    /// A demand was granted.
    Granted,
    /// A demand was refused or ignored.
    Refused,
    /// A feast was given.
    Feast,
    /// A tax gift, to this world or envied on another.
    TaxGift,
    /// A garrison was raised.
    Garrison,
    /// The sector of the world is overloaded.
    Overload,
    /// Something done elsewhere in the realm, heard of here.
    Heard,
    /// A foreign realm holds a monopoly on a good in the system (§91).
    Monopoly,
    /// The wave of a won uprising on Ordal (§89).
    Ordal,
    /// The world is fed under the line (`politics::hunger`): one memory per
    /// world, deeper every week, never faded by time.
    Hunger,
    /// Food was brought to the world (the Lotse).
    Fed,
}

impl Cause {
    /// The German name for the chronicle.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Cause::Law => "Gesetz",
            Cause::Seat => "Herrschersitz",
            Cause::Heeded => "Auf die Bürger eingegangen",
            Cause::Contested => "Umstrittenes System",
            Cause::PutDown => "Niedergeschlagen",
            Cause::Granted => "Forderung erfüllt",
            Cause::Refused => "Forderung abgelehnt",
            Cause::Feast => "Fest",
            Cause::TaxGift => "Steuergeschenk",
            Cause::Garrison => "Garnison",
            Cause::Overload => "Überlasteter Sektor",
            Cause::Heard => "Gehört aus dem Reich",
            Cause::Monopoly => "Fremdes Monopol",
            Cause::Ordal => "Welle aus Ordal: Stimmung",
            Cause::Hunger => "Hunger",
            Cause::Fed => "Nahrung gebracht",
        }
    }
}

/// One memory of a world: what, how heavy, since when.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Memory {
    /// Why.
    pub cause: Cause,
    /// The weight when it was fresh, before the traits.
    pub weight: i64,
    /// When it happened.
    pub since: GameMs,
}

/// The politics of one world.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Polity {
    /// The form of rule.
    #[serde(default)]
    pub form: Form,
    /// The traits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub traits: Vec<Trait>,
    /// What it remembers, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub memories: Vec<Memory>,
    /// The base of its mood, when it differs from `politics.base_mood`
    /// (a world of its own history, §4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<i64>,
    /// The inhabitants.
    #[serde(default)]
    pub people: i64,
    /// The strength of the garrison raised by the ruler.
    #[serde(default)]
    pub garrison: i64,
    /// A demand or an uprising that asks the ruler for a stance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub situation: Option<Situation>,
    /// Until when a settled world raises no new demand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calm_until: Option<GameMs>,
    /// Who occupies the world, if anyone (§85).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occupier: Option<PlayerId>,
    /// The fed share in ‰ of the last week, while it was under the line
    /// (the world hungers); `None` when it was fed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hunger_share: Option<i64>,
    /// The weekly steps the world does not hunger (food brought by the Lotse).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fed_weeks: i64,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "the signature serde asks for")]
fn is_zero(value: &i64) -> bool {
    *value == 0
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "the signature serde asks for")]
fn is_start(value: &GameMs) -> bool {
    value.0 == 0
}

/// What develops on a world and asks for a stance (§55).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Situation {
    /// The world demands a say; settled by itself at the deadline.
    Demand {
        /// Since when.
        since: GameMs,
        /// Until when the ruler may answer.
        deadline: GameMs,
    },
    /// The world rises; at the deadline it loots and spreads.
    Uprising {
        /// Since when.
        since: GameMs,
        /// When it next loots and spreads.
        deadline: GameMs,
        /// The strength of the rebels.
        strength: i64,
    },
}

impl Situation {
    /// The deadline.
    #[must_use]
    pub fn deadline(self) -> GameMs {
        match self {
            Situation::Demand { deadline, .. } | Situation::Uprising { deadline, .. } => deadline,
        }
    }
}

/// The politics of one realm.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Realm {
    /// The world with the seat of the ruler; the capital when not moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<Place>,
    /// When the seat last moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat_moved: Option<GameMs>,
    /// The option of each law that differs from its start.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub laws: BTreeMap<Law, usize>,
    /// Every law enacted or repealed, for the flood.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enacted: Vec<Enactment>,
    /// The seats of the council; an empty seat is missing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub council: BTreeMap<Office, Advisor>,
    /// Proposals the player said „Nie wieder“ to, by seat.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub silenced: Vec<Office>,
    /// The sectors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sectors: Vec<Sector>,
    /// A council not drawn yet: it is drawn from the founding when first
    /// read, so an idle realm costs no room in the snapshot (load run).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undrawn: Option<Undrawn>,
}

/// When a realm was founded and how loyal its first council is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Undrawn {
    /// The founding.
    pub moment: GameMs,
    /// The loyalty of the first council.
    pub loyalty: i64,
}

impl Realm {
    /// Draws the first council of `player` if it is not drawn yet.
    pub fn draw(&mut self, player: PlayerId) {
        let Some(founding) = self.undrawn.take() else { return };
        for (index, office) in Office::ALL.iter().enumerate() {
            let stream = u64::try_from(index).unwrap_or(0);
            let seed = orders::seed_of(player, stream, founding.moment);
            self.council
                .entry(*office)
                .or_insert_with(|| Advisor::drawn(*office, seed, founding.loyalty, founding.moment));
        }
    }

    /// The option of `law` in force.
    #[must_use]
    pub fn option_of(&self, statute: Law) -> usize {
        self.laws.get(&statute).copied().unwrap_or_else(|| statute.start())
    }

    /// The sector a world belongs to.
    #[must_use]
    pub fn sector_of(&self, place: Place) -> Option<usize> {
        self.sectors.iter().position(|sector| sector.worlds.contains(&place))
    }
}

/// A part of the world that clones by reference and copies itself only when
/// it is changed while shared: a world is cloned for every read and every
/// command, its politics change rarely (the load run of okf/architecture/ha.md).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shared<T>(std::sync::Arc<T>);

impl<T> std::ops::Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> Shared<T> {
    /// The part to change; copied first if another world shares it.
    pub fn make_mut(&mut self) -> &mut T {
        std::sync::Arc::make_mut(&mut self.0)
    }
}

impl<T: serde::Serialize> serde::Serialize for Shared<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.as_ref().serialize(serializer)
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Shared<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(|value| Self(std::sync::Arc::new(value)))
    }
}

/// The politics of the round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Politics {
    /// Each world with politics of its own; a world not listed lives under a
    /// governor, without traits or memories.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub worlds: BTreeMap<Place, Polity>,
    /// Each realm.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub realms: BTreeMap<PlayerId, Realm>,
    /// The end of the last week of politics whose hunger was settled.
    #[serde(default, skip_serializing_if = "is_start")]
    pub hunger_settled: GameMs,
}

/// One line of the sum that makes a mood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// What, in German.
    pub label: String,
    /// How much it adds.
    pub value: i64,
}

/// The seat of the ruler of `player`: moved, else the capital.
#[must_use]
pub fn seat(world: &World, player: PlayerId) -> Option<Place> {
    world
        .politics
        .realms
        .get(&player)
        .and_then(|realm| realm.seat)
        .or_else(|| world.players.get(&player).and_then(|seat| seat.capital))
}

/// The politics of the world at `place`, as it stands.
#[must_use]
pub fn polity(world: &World, place: Place) -> Polity {
    world.politics.worlds.get(&place).cloned().unwrap_or_default()
}

/// The mood of the world at `place` at `moment`, 0 to `politics.mood_max`.
#[must_use]
pub fn mood(world: &World, settings: &Settings, moment: GameMs, place: Place) -> i64 {
    let highest = settings.value(Param::PoliticsMoodMax, moment);
    reasons(world, settings, moment, place)
        .iter()
        .map(|reason| reason.value)
        .sum::<i64>()
        .clamp(0, highest)
}

/// Every reason of the mood at `place`: the base, the seat, the fit of the
/// form and each memory that has not faded.
#[must_use]
pub fn reasons(world: &World, settings: &Settings, moment: GameMs, place: Place) -> Vec<Reason> {
    let value = |param| settings.value(param, moment);
    let polity = polity(world, place);
    let mut lines = vec![Reason {
        label: "Grundstimmung".to_owned(),
        value: polity.base.unwrap_or_else(|| value(Param::PoliticsBaseMood)),
    }];
    let owner = world.universe.planets.get(&place).and_then(|planet| planet.owner);
    let seat_place = owner.and_then(|player| seat(world, player));
    if seat_place == Some(place) {
        let bonus = value(Param::PoliticsSeatBonus);
        lines.push(if polity.occupier.is_some() {
            Reason {
                label: "Herrschersitz unter Besatzung".to_owned(),
                value: -bonus,
            }
        } else {
            Reason {
                label: "Herrschersitz".to_owned(),
                value: bonus,
            }
        });
    } else if let Some(seat_place) = seat_place {
        let seat_form = polity_form(world, seat_place);
        lines.push(Reason {
            label: format!("{} unter {}", polity.form.label(), seat_form.label()),
            value: value(polity.form.fitness(seat_form)),
        });
    }
    if let Some(over) = owner.and_then(|player| overload_of(world, settings, moment, player, place))
        && over > 0
    {
        lines.push(Reason {
            label: "Überlasteter Sektor".to_owned(),
            value: over.saturating_mul(value(Param::PoliticsOverloadMood)),
        });
    }
    for memory in &polity.memories {
        let current = weight_now(settings, moment, &polity.traits, memory);
        if current != 0 {
            lines.push(Reason {
                label: memory.cause.label().to_owned(),
                value: current,
            });
        }
    }
    lines
}

/// The realm of `player` as it stands (a default one if none is stored).
#[must_use]
pub fn realm(world: &World, player: PlayerId) -> Realm {
    let mut stored = world.politics.realms.get(&player).cloned().unwrap_or_default();
    stored.draw(player);
    stored
}

/// The realm of `player` to change, its council drawn.
pub fn realm_mut(world: &mut World, player: PlayerId) -> &mut Realm {
    let stored = world.politics.make_mut().realms.entry(player).or_default();
    stored.draw(player);
    stored
}

/// The form of rule of the seat world of `player`.
#[must_use]
pub fn seat_form(world: &World, player: PlayerId) -> Form {
    seat(world, player).map_or_else(Form::default, |place| polity_form(world, place))
}

/// Whether the world at `place` is unruly: a demand or an uprising.
#[must_use]
pub fn unruly(world: &World, place: Place) -> bool {
    world
        .politics
        .worlds
        .get(&place)
        .is_some_and(|polity| polity.situation.is_some())
}

/// The load of the sector of `place` beyond what its governor carries.
#[must_use]
pub fn overload_of(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, place: Place) -> Option<i64> {
    let realm = world.politics.realms.get(&player)?;
    let sector = &realm.sectors[realm.sector_of(place)?];
    sector.governor.as_ref()?;
    Some(
        sector
            .load(|spot| (polity(world, spot), unruly(world, spot)), settings, moment)
            .over(),
    )
}

/// The share of its output the world at `place` keeps, in ‰: the sector
/// and the treasurer (§48, §87). The economy multiplies by it.
#[must_use]
pub fn output_share(world: &World, settings: &Settings, moment: GameMs, place: Place) -> i64 {
    let Some(player) = world.universe.planets.get(&place).and_then(|planet| planet.owner) else {
        return PER_MILLE;
    };
    // A drawn realm is only borrowed: this runs for every world of every stretch.
    let stored = world.politics.realms.get(&player);
    let drawn = stored
        .filter(|entry| entry.undrawn.is_some())
        .map(|_| realm(world, player));
    let stored = drawn.as_ref().or(stored);
    let treasurer = stored.map_or(Some(Standing::Loyal), |realm| {
        realm
            .council
            .get(&Office::Treasurer)
            .map(|advisor| advisor.standing(settings, moment))
    });
    let council = court::output_share(treasurer, seat_form(world, player), settings, moment);
    let sector = stored
        .and_then(|realm| realm.sector_of(place).map(|index| &realm.sectors[index]))
        .map_or(PER_MILLE, |sector| {
            let load = sector.load(|spot| (polity(world, spot), unruly(world, spot)), settings, moment);
            sector.output_share(load, settings, moment)
        });
    council * sector / PER_MILLE
}

/// The share of its work the council seat of `office` leaves, in ‰: the
/// loyalty of the advisor decides (§87); a seat that stands empty after a
/// defection works as badly as a sabotaging one, only the treasurer's empty
/// seat has its own number. Under tyranny nobody sabotages a seat that is
/// held, but an empty one still costs.
#[must_use]
pub fn office_share(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, office: Office) -> i64 {
    let stored = world.politics.realms.get(&player);
    let drawn = stored
        .filter(|entry| entry.undrawn.is_some())
        .map(|_| realm(world, player));
    let stored = drawn.as_ref().or(stored);
    let standing = stored.map_or(Some(Standing::Loyal), |entry| {
        entry
            .council
            .get(&office)
            .map(|advisor| advisor.standing(settings, moment))
    });
    let form = seat_form(world, player);
    if standing.is_none() && office != Office::Treasurer {
        // Even under tyranny: an empty seat is no sabotage but a loss (jsZ60).
        return PER_MILLE - settings.value(Param::PoliticsSabotageMalus, moment);
    }
    court::output_share(standing, form, settings, moment)
}

/// The loyalty of the advisor in `office` now, if the seat is held.
#[must_use]
pub fn loyalty_of(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, office: Office) -> Option<i64> {
    realm(world, player)
        .council
        .get(&office)
        .map(|advisor| advisor.loyalty_at(settings, moment))
}

/// How fast the reports of `player` age, in ‰ of the usual pace: the less the
/// spymaster works, the faster (§87, a quarter faster at a sabotaging one).
#[must_use]
pub fn aging_pace(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> i64 {
    PER_MILLE.saturating_add(PER_MILLE - office_share(world, settings, moment, player, Office::Spymaster))
}

/// How long new research of `player` takes, in ‰ of the usual time: the less
/// the astronomer works, the longer (§87, 10 % at a grumbling one).
#[must_use]
pub fn research_pace(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> i64 {
    PER_MILLE.saturating_add(PER_MILLE - office_share(world, settings, moment, player, Office::Astronomer))
}

/// How long a flight of `player` takes, in ‰ of the usual time: the less the
/// marshal works, the longer (§87, 10 % at a grumbling one).
#[must_use]
pub fn flight_pace(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> i64 {
    PER_MILLE.saturating_add(PER_MILLE - office_share(world, settings, moment, player, Office::Marshal))
}

fn polity_form(world: &World, place: Place) -> Form {
    world
        .politics
        .worlds
        .get(&place)
        .map_or_else(Form::default, |polity| polity.form)
}

/// The product of the weights of `traits`, in ‰.
#[must_use]
pub fn trait_factor(settings: &Settings, moment: GameMs, traits: &[Trait]) -> i64 {
    traits.iter().fold(PER_MILLE, |factor, item| {
        factor.saturating_mul(settings.value(item.weight(), moment)) / PER_MILLE
    })
}

/// What `memory` weighs at `moment` for a holder with `traits`: its weight
/// times the traits, shrinking evenly to nothing over the fading time and
/// rounded to the nearest point.
#[must_use]
pub fn weight_now(settings: &Settings, moment: GameMs, traits: &[Trait], memory: &Memory) -> i64 {
    let fade = settings
        .value(Param::PoliticsMemoryFadeWeeks, moment)
        .saturating_mul(settings.value(Param::PoliticsWeekMs, moment))
        .max(1);
    // Hunger leaves only by being fed, not with time.
    let elapsed = if memory.cause == Cause::Hunger {
        0
    } else {
        (moment.0 - memory.since.0).max(0)
    };
    if elapsed >= fade {
        return 0;
    }
    let weighed =
        i128::from(memory.weight) * i128::from(trait_factor(settings, moment, traits)) / i128::from(PER_MILLE);
    let span = i128::from(fade);
    // Rounded to the nearest whole point, so what a decision shows beforehand
    // is what it brings a moment later (a fresh −3 stays −3).
    let left = (weighed * i128::from(fade - elapsed) * 2 + weighed.signum() * span) / (2 * span);
    i64::try_from(left).unwrap_or(0)
}

/// Adds a memory to the world at `place`: the only way another system moves
/// a mood. Memories that have faded are dropped on the way.
pub fn remember(world: &mut World, settings: &Settings, place: Place, cause: Cause, weight: i64, moment: GameMs) {
    let polity = world.politics.make_mut().worlds.entry(place).or_default();
    let traits = polity.traits.clone();
    polity
        .memories
        .retain(|memory| weight_now(settings, moment, &traits, memory) != 0);
    polity.memories.push(Memory {
        cause,
        weight,
        since: moment,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    fn realm() -> (World, Settings, Place) {
        let mut world = World::default();
        let settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        (world, settings, capital)
    }

    fn other_world(world: &mut World, capital: Place) -> Place {
        let place = *world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| planet.owner.is_none() && **place != capital)
            .unwrap()
            .0;
        world.universe.grant(place, Some(PlayerId(1)));
        place
    }

    #[test]
    fn the_seat_world_has_the_bonus_and_moves_with_it() {
        let (mut world, settings, capital) = realm();
        let nox = other_world(&mut world, capital);
        assert_eq!(seat(&world, PlayerId(1)), Some(capital));
        assert_eq!(mood(&world, &settings, GameMs(0), capital), 72 + 8);
        assert_eq!(
            mood(&world, &settings, GameMs(0), nox),
            72 + 3,
            "governor under governor"
        );
        world.politics.make_mut().realms.entry(PlayerId(1)).or_default().seat = Some(nox);
        assert_eq!(mood(&world, &settings, GameMs(0), nox), 80);
        assert_eq!(mood(&world, &settings, GameMs(0), capital), 75);
    }

    #[test]
    fn the_form_fits_the_form_of_the_seat() {
        let (mut world, settings, capital) = realm();
        let nox = other_world(&mut world, capital);
        world.politics.make_mut().worlds.entry(nox).or_default().form = Form::People;
        world.politics.make_mut().worlds.entry(capital).or_default().form = Form::Tyranny;
        assert_eq!(
            mood(&world, &settings, GameMs(0), nox),
            72 - 10,
            "democracies hate tyranny"
        );
        world.politics.make_mut().worlds.entry(capital).or_default().form = Form::People;
        assert_eq!(mood(&world, &settings, GameMs(0), nox), 72 + 8, "and love democracy");
        let lines = reasons(&world, &settings, GameMs(0), nox);
        assert_eq!(lines[1].label, "Volksherrschaft unter Volksherrschaft");
    }

    #[test]
    fn a_memory_is_weighed_by_traits_and_fades() {
        let (mut world, settings, capital) = realm();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        remember(&mut world, &settings, capital, Cause::PutDown, -20, GameMs(0));
        assert_eq!(mood(&world, &settings, GameMs(0), capital), 60);
        assert_eq!(mood(&world, &settings, GameMs(6 * week), capital), 70, "half faded");
        assert_eq!(mood(&world, &settings, GameMs(12 * week), capital), 80, "gone");
        world.politics.make_mut().worlds.get_mut(&capital).unwrap().traits = vec![Trait::FreedomLoving, Trait::Loyal];
        assert_eq!(mood(&world, &settings, GameMs(0), capital), 80 - 15, "1.5 × 0.5 of 20");
        remember(&mut world, &settings, capital, Cause::Feast, 5, GameMs(13 * week));
        assert_eq!(
            world.politics.worlds[&capital].memories.len(),
            1,
            "the faded one is dropped"
        );
    }

    #[test]
    fn a_fresh_memory_keeps_its_weight_to_the_nearest_point() {
        let (_, settings, _) = realm();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        let fade = settings.value(Param::PoliticsMemoryFadeWeeks, GameMs(0)) * week;
        let memory = Memory {
            cause: Cause::Law,
            weight: -3,
            since: GameMs(0),
        };
        let weigh = |moment| weight_now(&settings, GameMs(moment), &[], &memory);
        assert_eq!(weigh(0), -3);
        assert_eq!(weigh(1), -3, "a moment later it still weighs the same");
        assert_eq!(weigh(fade / 2), -2, "half faded rounds to the nearest point");
        assert_eq!(weigh(fade - 1), 0);
        let gain = Memory { weight: 3, ..memory };
        assert_eq!(weight_now(&settings, GameMs(1), &[], &gain), 3);
    }

    #[test]
    fn the_mood_stays_in_its_range() {
        let (mut world, settings, capital) = realm();
        remember(&mut world, &settings, capital, Cause::Granted, 500, GameMs(0));
        assert_eq!(mood(&world, &settings, GameMs(0), capital), 100);
        remember(&mut world, &settings, capital, Cause::Refused, -900, GameMs(0));
        assert_eq!(mood(&world, &settings, GameMs(0), capital), 0);
    }

    #[test]
    fn every_param_of_the_tables_is_distinct() {
        let mut fits: Vec<Param> = Form::ALL
            .iter()
            .flat_map(|world| Form::ALL.iter().map(move |seat| world.fitness(*seat)))
            .collect();
        fits.sort();
        fits.dedup();
        assert_eq!(fits.len(), Form::ALL.len() * Form::ALL.len());
        let mut weights: Vec<Param> = Trait::ALL.iter().map(|item| item.weight()).collect();
        weights.sort();
        weights.dedup();
        assert_eq!(weights.len(), Trait::ALL.len());
        assert!(Trait::ALL.iter().all(|item| !item.label().is_empty()));
    }

    fn distinct(texts: Vec<&str>) {
        assert!(
            texts.iter().all(|text| !text.is_empty() && *text != "xyzzy"),
            "{texts:?}"
        );
        let count = texts.len();
        let mut sorted = texts;
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), count, "{sorted:?}");
    }

    #[test]
    fn codes_read_back_and_labels_are_distinct() {
        use super::orders::{Answer, Measure};
        for form in Form::ALL {
            assert_eq!(Form::from_code(form.code()), Some(*form));
        }
        assert_eq!(Form::from_code("nichts"), None);
        distinct(Form::ALL.iter().map(|form| form.code()).collect());
        distinct(Trait::ALL.iter().map(|item| item.label()).collect());
        let causes = [
            Cause::Law,
            Cause::Seat,
            Cause::Heeded,
            Cause::Contested,
            Cause::PutDown,
            Cause::Granted,
            Cause::Refused,
            Cause::Feast,
            Cause::TaxGift,
            Cause::Garrison,
            Cause::Overload,
            Cause::Heard,
            Cause::Monopoly,
        ];
        distinct(causes.iter().map(|cause| cause.label()).collect());
        for answer in Answer::ALL {
            assert_eq!(Answer::from_code(answer.code()), Some(*answer));
        }
        assert_eq!(Answer::from_code("nichts"), None);
        distinct(Answer::ALL.iter().map(|answer| answer.code()).collect());
        for measure in Measure::ALL {
            assert_eq!(Measure::from_code(measure.code()), Some(*measure));
        }
        assert_eq!(Measure::from_code("nichts"), None);
        distinct(Measure::ALL.iter().map(|measure| measure.code()).collect());
        distinct(Measure::ALL.iter().map(|measure| measure.label()).collect());
        distinct(Office::ALL.iter().map(|office| office.label()).collect());
        distinct(Office::ALL.iter().map(|office| office.domain()).collect());
    }

    #[test]
    fn a_memory_fades_from_its_own_time() {
        let settings = Settings::defaults();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        let fade = settings.value(Param::PoliticsMemoryFadeWeeks, GameMs(0));
        let memory = Memory {
            cause: Cause::Feast,
            weight: fade * 10,
            since: GameMs(week * 3),
        };
        assert_eq!(weight_now(&settings, GameMs(week * 3), &[], &memory), fade * 10);
        assert_eq!(weight_now(&settings, GameMs(week * 4), &[], &memory), (fade - 1) * 10);
    }

    #[test]
    fn a_quiet_world_is_not_unruly() {
        let (mut world, _settings, capital) = realm();
        assert!(!unruly(&world, capital));
        world.politics.make_mut().worlds.entry(capital).or_default().situation = Some(Situation::Demand {
            since: GameMs(0),
            deadline: GameMs(1),
        });
        assert!(unruly(&world, capital));
    }
}

#[cfg(test)]
mod hunger_tests;
