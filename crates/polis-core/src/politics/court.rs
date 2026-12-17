//! The council of advisors (§15, §26, v3-advisors-court.md): five seats,
//! each with a person who has traits and a loyalty that recovers over time,
//! is graded (§87: output, then blocking or sabotage, then leaving) and moves
//! with laws, followed and ignored proposals.

use polis_config::{GameMs, Param, Settings};

use super::{Form, Trait, trait_factor};
use crate::rng::Rng;

/// A seat of the council.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Office {
    /// „Kämmerer“: economy, trade, energy.
    Treasurer,
    /// „Marschall“: fleets, defence.
    Marshal,
    /// „Späherin“: intelligence, intrigue.
    Spymaster,
    /// „Astronomin“: research, horizon, finds.
    Astronomer,
    /// „Sprecher des Herolds“: diplomacy, guild, peoples.
    Herald,
}

impl Office {
    /// Every seat, in the order of the council.
    pub const ALL: &[Office] = &[
        Office::Treasurer,
        Office::Marshal,
        Office::Spymaster,
        Office::Astronomer,
        Office::Herald,
    ];

    /// The stable code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Office::Treasurer => "kaem",
            Office::Marshal => "mar",
            Office::Spymaster => "spae",
            Office::Astronomer => "astr",
            Office::Herald => "her",
        }
    }

    /// The seat of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|office| office.code() == code)
    }

    /// The German title.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Office::Treasurer => "Kämmerer",
            Office::Marshal => "Marschall",
            Office::Spymaster => "Späherin",
            Office::Astronomer => "Astronomin",
            Office::Herald => "Sprecher des Herolds",
        }
    }

    /// What the seat looks after.
    #[must_use]
    pub fn domain(self) -> &'static str {
        match self {
            Office::Treasurer => "Wirtschaft, Handel, Energie",
            Office::Marshal => "Flotten und Verteidigung",
            Office::Spymaster => "Aufklärung und Intrigen",
            Office::Astronomer => "Forschung und Funde",
            Office::Herald => "Diplomatie, Gilde und Völker",
        }
    }

    /// Whether the seat blocks `law` when its loyalty is low (§87).
    #[must_use]
    pub fn guards(self, statute: super::Law) -> bool {
        use super::Law;
        matches!(
            (self, statute),
            (
                Office::Treasurer,
                Law::Taxes | Law::Trade | Law::PromethiumToShipyards | Law::BuildByFocus
            ) | (Office::Marshal, Law::Conscription | Law::WakeOnAttack)
                | (Office::Spymaster, Law::QuietSalvage)
                | (Office::Herald, Law::Peoples | Law::Republic)
        )
    }

    /// The names a person in this seat is drawn from.
    fn names(self) -> &'static [&'static str] {
        match self {
            Office::Treasurer => &["Veska Lorn", "Odric Paal", "Mara Venn"],
            Office::Marshal => &["Brannoc Teyl", "Ilse Vael", "Dorn Asker"],
            Office::Spymaster => &["Sefa Nyl", "Ysolde Marr", "Kett Arvin"],
            Office::Astronomer => &["Lior Quell", "Thessa Morr", "Ane Corvel"],
            Office::Herald => &["Cassian Rhee", "Oren Dask", "Mira Okon"],
        }
    }
}

/// How a seat stands, by its loyalty (§87 grading).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    /// Serves well.
    Loyal,
    /// Under `politics.loyalty_output`: −10 % in its area.
    Grumbling,
    /// Under `politics.loyalty_block`: blocks its laws or sabotages.
    Blocking,
    /// Under `politics.loyalty_leave`: leaves.
    Leaving,
}

/// A person in a seat of the council.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Advisor {
    /// The name.
    pub name: String,
    /// The visible traits.
    pub traits: Vec<Trait>,
    /// The loyalty at `since`.
    pub loyalty: i64,
    /// The loyalty it recovers to.
    pub base: i64,
    /// When `loyalty` was last set.
    pub since: GameMs,
    /// Proposals passed over in a row.
    #[serde(default)]
    pub ignored: i64,
}

/// The names of governors (the study's `GV`).
const GOVERNORS: &[&str] = &[
    "Statthalterin Ilse Vael",
    "Legat Corvin Vael",
    "Exarchin Thessa Morr",
    "Markgraf Oren Dask",
    "Präfektin Yara Sol",
    "Vogt Brann Keld",
    "Legatin Mira Okon",
];

/// The traits an advisor may be drawn with.
const DRAWN: &[Trait] = &[
    Trait::Loyal,
    Trait::Ambitious,
    Trait::Pragmatic,
    Trait::Pious,
    Trait::Mercantile,
    Trait::Thorough,
    Trait::Proud,
    Trait::Vain,
    Trait::Fearful,
];

impl Advisor {
    /// A drawn person for `office` with `loyalty`, from the seed `seed`.
    #[must_use]
    pub fn drawn(office: Office, seed: u64, loyalty: i64, moment: GameMs) -> Self {
        Self::drawn_from(office.names(), seed, loyalty, moment)
    }

    /// A drawn governor of a sector.
    #[must_use]
    pub fn governor(seed: u64, loyalty: i64, moment: GameMs) -> Self {
        Self::drawn_from(GOVERNORS, seed, loyalty, moment)
    }

    fn drawn_from(names: &[&str], seed: u64, loyalty: i64, moment: GameMs) -> Self {
        let mut random = Rng::new(seed);
        let name = names[pick(&mut random, names.len())];
        let first = DRAWN[pick(&mut random, DRAWN.len())];
        let second = DRAWN[pick(&mut random, DRAWN.len())];
        let mut traits = vec![first];
        if second != first {
            traits.push(second);
        }
        Self {
            name: name.to_owned(),
            traits,
            loyalty,
            base: loyalty,
            since: moment,
            ignored: 0,
        }
    }

    /// The loyalty at `moment`: recovered by `politics.loyalty_recovery` per
    /// week up to its base.
    #[must_use]
    pub fn loyalty_at(&self, settings: &Settings, moment: GameMs) -> i64 {
        if self.loyalty >= self.base {
            return self.loyalty;
        }
        let week = settings.value(Param::PoliticsWeekMs, moment).max(1);
        let weeks = (moment.0 - self.since.0).max(0) / week;
        self.loyalty
            .saturating_add(weeks.saturating_mul(settings.value(Param::PoliticsLoyaltyRecovery, moment)))
            .min(self.base)
    }

    /// Changes the loyalty by `delta` at `moment`, weighed by the traits when
    /// `weighed`, within 0 and `politics.loyalty_max`.
    pub fn shift(&mut self, settings: &Settings, moment: GameMs, delta: i64, weighed: bool) {
        let delta = if weighed {
            delta.saturating_mul(trait_factor(settings, moment, &self.traits)) / crate::universe::PER_MILLE
        } else {
            delta
        };
        let highest = settings.value(Param::PoliticsLoyaltyMax, moment);
        self.loyalty = self
            .loyalty_at(settings, moment)
            .saturating_add(delta)
            .clamp(0, highest);
        self.since = moment;
    }

    /// The standing at `moment`.
    #[must_use]
    pub fn standing(&self, settings: &Settings, moment: GameMs) -> Standing {
        standing_of(self.loyalty_at(settings, moment), settings, moment)
    }

    /// Whether the person rebels instead of leaving quietly (§87).
    #[must_use]
    pub fn rebellious(&self) -> bool {
        self.traits
            .iter()
            .any(|item| matches!(item, Trait::Ambitious | Trait::Proud | Trait::Vain))
    }
}

/// The standing of a seat with `loyalty`.
#[must_use]
pub fn standing_of(loyalty: i64, settings: &Settings, moment: GameMs) -> Standing {
    let value = |param| settings.value(param, moment);
    if loyalty < value(Param::PoliticsLoyaltyLeave) {
        Standing::Leaving
    } else if loyalty < value(Param::PoliticsLoyaltyBlock) {
        Standing::Blocking
    } else if loyalty < value(Param::PoliticsLoyaltyOutput) {
        Standing::Grumbling
    } else {
        Standing::Loyal
    }
}

/// The output a seat leaves of its area, in ‰, under the form of the seat
/// world: under tyranny nobody sabotages (§87, answers of 2026-12-10).
#[must_use]
pub fn output_share(standing: Option<Standing>, seat_form: Form, settings: &Settings, moment: GameMs) -> i64 {
    let value = |param| settings.value(param, moment);
    let full = crate::universe::PER_MILLE;
    match standing {
        Some(Standing::Loyal) => full,
        Some(Standing::Grumbling) => full - value(Param::PoliticsOutputMalus),
        Some(Standing::Blocking | Standing::Leaving) if seat_form == Form::Tyranny => {
            full - value(Param::PoliticsOutputMalus)
        }
        Some(Standing::Blocking | Standing::Leaving) => full - value(Param::PoliticsSabotageMalus),
        None => full - value(Param::PoliticsEmptySeatMalus),
    }
}

fn pick(random: &mut Rng, length: usize) -> usize {
    usize::try_from(random.below(u64::try_from(length).unwrap_or(1))).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loyalty_recovers_up_to_its_base() {
        let settings = Settings::defaults();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        let mut advisor = Advisor::drawn(Office::Treasurer, 7, 60, GameMs(0));
        advisor.traits.clear();
        advisor.shift(&settings, GameMs(0), -20, true);
        assert_eq!(advisor.loyalty_at(&settings, GameMs(0)), 40);
        assert_eq!(advisor.loyalty_at(&settings, GameMs(3 * week)), 46);
        assert_eq!(advisor.loyalty_at(&settings, GameMs(100 * week)), 60);
        assert_eq!(advisor.standing(&settings, GameMs(0)), Standing::Grumbling);
    }

    #[test]
    fn traits_weigh_the_displeasure() {
        let settings = Settings::defaults();
        let mut advisor = Advisor::drawn(Office::Marshal, 3, 60, GameMs(0));
        advisor.traits = vec![Trait::Loyal];
        advisor.shift(&settings, GameMs(0), -6, true);
        assert_eq!(advisor.loyalty, 57, "loyal ones take it half as hard");
        advisor.traits = vec![Trait::Ambitious];
        advisor.shift(&settings, GameMs(0), -6, true);
        assert_eq!(advisor.loyalty, 48);
        assert!(advisor.rebellious());
        advisor.shift(&settings, GameMs(0), -40, false);
        assert_eq!(advisor.loyalty, 8);
        assert_eq!(advisor.standing(&settings, GameMs(0)), Standing::Leaving);
    }

    #[test]
    fn the_grades_of_loyalty() {
        let settings = Settings::defaults();
        let at = |loyalty| standing_of(loyalty, &settings, GameMs(0));
        assert_eq!(at(50), Standing::Loyal);
        assert_eq!(at(49), Standing::Grumbling);
        assert_eq!(at(29), Standing::Blocking);
        assert_eq!(at(14), Standing::Leaving);
        let share = |standing, form| output_share(Some(standing), form, &settings, GameMs(0));
        assert_eq!(share(Standing::Loyal, Form::Governor), 1000);
        assert_eq!(share(Standing::Grumbling, Form::Governor), 900);
        assert_eq!(share(Standing::Blocking, Form::Governor), 750);
        assert_eq!(
            share(Standing::Blocking, Form::Tyranny),
            900,
            "nobody sabotages a tyrant"
        );
        assert_eq!(output_share(None, Form::Governor, &settings, GameMs(0)), 800);
    }

    #[test]
    fn the_same_seed_draws_the_same_person() {
        let first = Advisor::drawn(Office::Herald, 11, 60, GameMs(0));
        assert_eq!(first, Advisor::drawn(Office::Herald, 11, 60, GameMs(0)));
        assert!(
            Office::ALL
                .iter()
                .all(|office| Office::from_code(office.code()) == Some(*office))
        );
        assert!(Office::Treasurer.guards(super::super::Law::Taxes));
        assert!(!Office::Herald.guards(super::super::Law::Taxes));
    }

    #[test]
    fn names_differ_per_seat_and_draws_vary() {
        let mut every = Vec::new();
        for office in Office::ALL {
            assert!(office.names().len() > 1);
            every.extend_from_slice(office.names());
        }
        let count = every.len();
        every.sort_unstable();
        every.dedup();
        assert_eq!(every.len(), count, "names repeat between seats");
        let mut drawn: Vec<String> = (0..40)
            .map(|seed| Advisor::drawn(Office::Treasurer, seed, 60, GameMs(0)).name)
            .collect();
        drawn.sort_unstable();
        drawn.dedup();
        assert_eq!(drawn.len(), Office::Treasurer.names().len(), "{drawn:?}");
        let mut singles = 0;
        for seed in 0..40 {
            let person = Advisor::governor(seed, 60, GameMs(0));
            let mut traits = person.traits.clone();
            traits.dedup();
            assert_eq!(traits.len(), person.traits.len(), "a trait twice");
            if person.traits.len() == 1 {
                singles += 1;
            }
        }
        assert!(singles < 40, "never two traits");
    }

    #[test]
    fn loyalty_recovers_from_its_own_time() {
        let settings = Settings::defaults();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        let recovery = settings.value(Param::PoliticsLoyaltyRecovery, GameMs(0));
        let mut person = Advisor::governor(1, 60, GameMs(0));
        person.loyalty = 20;
        person.since = GameMs(week * 5);
        assert_eq!(person.loyalty_at(&settings, GameMs(week * 6)), 20 + recovery);
    }

    #[test]
    fn standings_switch_exactly_at_their_limits() {
        let settings = Settings::defaults();
        let value = |param| settings.value(param, GameMs(0));
        let at = |loyalty| standing_of(loyalty, &settings, GameMs(0));
        assert_eq!(at(value(Param::PoliticsLoyaltyLeave)), Standing::Blocking);
        assert_eq!(at(value(Param::PoliticsLoyaltyBlock)), Standing::Grumbling);
        assert_eq!(at(value(Param::PoliticsLoyaltyOutput)), Standing::Loyal);
        let mut person = Advisor::governor(1, 60, GameMs(0));
        person.traits = vec![Trait::Loyal, Trait::Thorough];
        assert!(!person.rebellious());
        person.traits.push(Trait::Vain);
        assert!(person.rebellious());
    }
}
