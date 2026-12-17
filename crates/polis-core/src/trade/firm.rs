//! The trading house of ideas section 91 (#144): a realm founds one and
//! picks one of three bents (rule K5); it may change the bent only after
//! `trade.firm_lock_ms`. Frachtführer: each freighter of a route carries
//! `trade.firm_carrier_permille` of its load. Kunsthandwerk: made goods sell
//! on own routes for `trade.firm_craft_permille` (owner, 2026-12-16).
//! Kreditgeber: the realm gives letters of credit instead of the Hanse and
//! gets their instalments (`trade::money`).

use polis_config::{GameMs, Param};

use super::Terms;
use super::hanse::{HanseEvent, charge};
use crate::universe::{Good, PER_MILLE};
use crate::world::{PlayerId, Refusal, World};

/// The bent of a trading house, one of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Bent {
    /// Frachtführer: more cargo per freighter.
    Carrier,
    /// Kreditgeber: the realm gives letters of credit.
    Lender,
    /// Kunsthandwerk: crafted goods.
    Craft,
}

impl Bent {
    /// Every bent.
    pub const ALL: &[Bent] = &[Bent::Carrier, Bent::Lender, Bent::Craft];

    /// The name in the game.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Bent::Carrier => "Frachtführer",
            Bent::Lender => "Kreditgeber",
            Bent::Craft => "Kunsthandwerk",
        }
    }

    /// What it does, in the game.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Bent::Carrier => "Jeder Frachtläufer deiner Routen trägt mehr.",
            Bent::Lender => "Dein Reich leiht anderen Akkreditive statt der Hanse und bekommt die Raten.",
            Bent::Craft => "Hergestellte Waren bringen auf deinen Routen mehr.",
        }
    }

    /// The code of an action.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Bent::Carrier => "fracht",
            Bent::Lender => "kredit",
            Bent::Craft => "kunst",
        }
    }

    /// The bent of `code`.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|bent| bent.code() == code)
    }
}

/// The trading house of a realm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Firm {
    /// The bent.
    pub bent: Bent,
    /// When it was picked.
    pub chosen: GameMs,
}

/// The trading house of `player`.
#[must_use]
pub fn firm(world: &World, player: PlayerId) -> Option<Firm> {
    world.trade.hanse.firms.get(&player).copied()
}

/// When `found` may change its bent.
#[must_use]
pub fn free_at(terms: &Terms<'_>, found: Firm) -> GameMs {
    GameMs(found.chosen.0 + terms.value(Param::TradeFirmLockMs))
}

/// Founds the trading house of `player` or changes its bent.
///
/// # Errors
///
/// The same bent again, a bent still locked, or too little Adamant to found.
pub fn choose(world: &mut World, terms: &Terms<'_>, player: PlayerId, bent: Bent) -> Result<HanseEvent, Refusal> {
    let founded = match firm(world, player) {
        Some(found) if found.bent == bent => {
            return Err(Refusal::NotAllowed("Diese Ausrichtung hat dein Handelshaus schon"));
        }
        Some(found) if terms.moment() < free_at(terms, found) => {
            return Err(Refusal::NotAllowed("Die Ausrichtung ist noch gesperrt"));
        }
        Some(_) => false,
        None => {
            charge(world, player, terms.value(Param::TradeFirmCostAdamant))?;
            true
        }
    };
    world.trade.hanse.firms.insert(
        player,
        Firm {
            bent,
            chosen: terms.moment(),
        },
    );
    Ok(HanseEvent::Chosen { player, bent, founded })
}

/// The freighters a route of `player` needs for `amount`.
#[must_use]
pub fn freighters_for(world: &World, terms: &Terms<'_>, player: PlayerId, amount: i64) -> i64 {
    let mut capacity = terms.value(Param::TradeFreighterCapacity);
    if firm(world, player).is_some_and(|found| found.bent == Bent::Carrier) {
        capacity = capacity.saturating_mul(terms.value(Param::TradeFirmCarrierPermille)) / PER_MILLE;
    }
    let capacity = capacity.max(1);
    (amount.max(0) + capacity - 1) / capacity
}

/// The factor (‰) on what a route of `player` earns with `good`: a house of
/// Kunsthandwerk sells made goods dearer; else 1000.
#[must_use]
pub fn sale_factor(world: &World, terms: &Terms<'_>, player: PlayerId, good: Good) -> i64 {
    let crafted = firm(world, player).is_some_and(|found| found.bent == Bent::Craft);
    if crafted && !good.inputs().is_empty() {
        terms.value(Param::TradeFirmCraftPermille)
    } else {
        PER_MILLE
    }
}
