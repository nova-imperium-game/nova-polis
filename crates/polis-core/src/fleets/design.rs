//! Hulls, parts and designs (ideas sections 44, 50 and 65): every hull has a
//! standard design that costs nothing; a changed design is developed for
//! Adamant and time before a shipyard may build it.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::universe::{PER_MILLE, Price};

/// The numbers of the fleets valid at one game time.
#[derive(Clone, Copy, Debug)]
pub struct Rules<'set> {
    /// The settings of the round.
    pub settings: &'set Settings,
    /// The game time the numbers are read at.
    pub moment: GameMs,
}

impl Rules<'_> {
    /// The value of `param` at the moment.
    #[must_use]
    pub fn value(&self, param: Param) -> i64 {
        self.settings.value(param, self.moment)
    }
}

/// The hull of a ship: its base pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hull {
    /// Abfangjäger: small, fast, in squadrons.
    Interceptor,
    /// Fregatte.
    Frigate,
    /// Jagdkreuzer.
    Hunter,
    /// Kathedralschiff: the capital ship.
    Cathedral,
    /// Mutterschiff: slow, carries fleets (section 8).
    Mothership,
    /// Bergungsschiff: unarmed, mines an asteroid belt for its realm
    /// (sections 8 and 12, E/v3-politics/6).
    Salvage,
}

/// The params of one hull.
struct HullParams {
    size: Param,
    structure: Param,
    cost: Param,
    slots: Param,
    speed: Param,
    build_ms: Param,
}

impl Hull {
    /// Every hull, small to large.
    pub const ALL: &[Hull] = &[
        Hull::Interceptor,
        Hull::Frigate,
        Hull::Hunter,
        Hull::Cathedral,
        Hull::Mothership,
        Hull::Salvage,
    ];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Hull::Interceptor => "Abfangjäger",
            Hull::Frigate => "Fregatte",
            Hull::Hunter => "Jagdkreuzer",
            Hull::Cathedral => "Kathedralschiff",
            Hull::Mothership => "Mutterschiff",
            Hull::Salvage => "Bergungsschiff",
        }
    }

    /// The code of the study (`aj`, `fr`, `jk`, `ks`, `ms`).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Hull::Interceptor => "aj",
            Hull::Frigate => "fr",
            Hull::Hunter => "jk",
            Hull::Cathedral => "ks",
            Hull::Mothership => "ms",
            Hull::Salvage => "bs",
        }
    }

    /// The hull of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Hull::ALL.iter().copied().find(|hull| hull.code() == code)
    }

    /// Whether it is a capital ship (target of „Großkampfschiffe zuerst“, carrier of
    /// rare items such as the cutting beam).
    #[must_use]
    pub fn is_capital(self) -> bool {
        matches!(self, Hull::Cathedral | Hull::Mothership)
    }

    fn params(self) -> HullParams {
        match self {
            Hull::Interceptor => HullParams {
                size: Param::FleetsInterceptorSize,
                structure: Param::FleetsInterceptorStructure,
                cost: Param::FleetsInterceptorCost,
                slots: Param::FleetsInterceptorSlots,
                speed: Param::FleetsInterceptorSpeed,
                build_ms: Param::FleetsInterceptorBuildMs,
            },
            Hull::Frigate => HullParams {
                size: Param::FleetsFrigateSize,
                structure: Param::FleetsFrigateStructure,
                cost: Param::FleetsFrigateCost,
                slots: Param::FleetsFrigateSlots,
                speed: Param::FleetsFrigateSpeed,
                build_ms: Param::FleetsFrigateBuildMs,
            },
            Hull::Hunter => HullParams {
                size: Param::FleetsHunterSize,
                structure: Param::FleetsHunterStructure,
                cost: Param::FleetsHunterCost,
                slots: Param::FleetsHunterSlots,
                speed: Param::FleetsHunterSpeed,
                build_ms: Param::FleetsHunterBuildMs,
            },
            Hull::Cathedral => HullParams {
                size: Param::FleetsCathedralSize,
                structure: Param::FleetsCathedralStructure,
                cost: Param::FleetsCathedralCost,
                slots: Param::FleetsCathedralSlots,
                speed: Param::FleetsCathedralSpeed,
                build_ms: Param::FleetsCathedralBuildMs,
            },
            Hull::Mothership => HullParams {
                size: Param::FleetsMothershipSize,
                structure: Param::FleetsMothershipStructure,
                cost: Param::FleetsMothershipCost,
                slots: Param::FleetsMothershipSlots,
                speed: Param::FleetsMothershipSpeed,
                build_ms: Param::FleetsMothershipBuildMs,
            },
            Hull::Salvage => HullParams {
                size: Param::FleetsSalvageSize,
                structure: Param::FleetsSalvageStructure,
                cost: Param::FleetsSalvageCost,
                slots: Param::FleetsSalvageSlots,
                speed: Param::FleetsSalvageSpeed,
                build_ms: Param::FleetsSalvageBuildMs,
            },
        }
    }

    /// The size: the factor of every part on this hull.
    #[must_use]
    pub fn size(self, rules: Rules<'_>) -> i64 {
        rules.value(self.params().size)
    }

    /// The structure of the bare hull.
    #[must_use]
    pub fn structure(self, rules: Rules<'_>) -> i64 {
        rules.value(self.params().structure)
    }

    /// The Adamant of the bare hull.
    #[must_use]
    pub fn cost(self, rules: Rules<'_>) -> i64 {
        rules.value(self.params().cost)
    }

    /// The parts the hull takes without losing speed.
    #[must_use]
    pub fn slots(self, rules: Rules<'_>) -> i64 {
        rules.value(self.params().slots)
    }

    /// The speed of the bare hull in map units per hour.
    #[must_use]
    pub fn speed(self, rules: Rules<'_>) -> i64 {
        rules.value(self.params().speed)
    }

    /// The time a shipyard needs for one ship.
    #[must_use]
    pub fn build_ms(self, rules: Rules<'_>) -> i64 {
        rules.value(self.params().build_ms)
    }

    /// The parts of the standard design.
    #[must_use]
    pub fn standard(self, rules: Rules<'_>) -> Parts {
        let pairs: &[(Part, Param)] = match self {
            Hull::Interceptor => &[
                (Part::Blaster, Param::FleetsStandardInterceptorBlaster),
                (Part::Drive, Param::FleetsStandardInterceptorDrive),
                (Part::Wing, Param::FleetsStandardInterceptorWing),
            ],
            Hull::Frigate => &[
                (Part::Blaster, Param::FleetsStandardFrigateBlaster),
                (Part::Lance, Param::FleetsStandardFrigateLance),
                (Part::Drive, Param::FleetsStandardFrigateDrive),
                (Part::Shield, Param::FleetsStandardFrigateShield),
            ],
            Hull::Hunter => &[
                (Part::Lance, Param::FleetsStandardHunterLance),
                (Part::Blaster, Param::FleetsStandardHunterBlaster),
                (Part::Drive, Param::FleetsStandardHunterDrive),
                (Part::Shield, Param::FleetsStandardHunterShield),
                (Part::Wing, Param::FleetsStandardHunterWing),
            ],
            Hull::Cathedral => &[
                (Part::Lance, Param::FleetsStandardCathedralLance),
                (Part::Rocket, Param::FleetsStandardCathedralRocket),
                (Part::Flak, Param::FleetsStandardCathedralFlak),
                (Part::Drive, Param::FleetsStandardCathedralDrive),
                (Part::Shield, Param::FleetsStandardCathedralShield),
            ],
            Hull::Mothership => &[
                (Part::Drive, Param::FleetsStandardMothershipDrive),
                (Part::Shield, Param::FleetsStandardMothershipShield),
                (Part::Flak, Param::FleetsStandardMothershipFlak),
            ],
            Hull::Salvage => &[(Part::Drive, Param::FleetsStandardSalvageDrive)],
        };
        pairs
            .iter()
            .map(|(part, param)| (*part, rules.value(*param)))
            .filter(|(_, count)| *count > 0)
            .collect()
    }
}

/// A part of a ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    /// Light weapon.
    Blaster,
    /// Heavy weapon (Lichtlanze).
    Lance,
    /// Rocket launcher.
    Rocket,
    /// Flak against squadrons.
    Flak,
    /// Shield generator.
    Shield,
    /// Armour plates.
    Armour,
    /// Engine.
    Drive,
    /// Wing.
    Wing,
}

impl Part {
    /// Every part.
    pub const ALL: &[Part] = &[
        Part::Blaster,
        Part::Lance,
        Part::Rocket,
        Part::Flak,
        Part::Shield,
        Part::Armour,
        Part::Drive,
        Part::Wing,
    ];

    /// The German name of one part.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Part::Blaster => "Blaster",
            Part::Lance => "Lichtlanze",
            Part::Rocket => "Raketenwerfer",
            Part::Flak => "Flak",
            Part::Shield => "Schildgenerator",
            Part::Armour => "Panzerplatte",
            Part::Drive => "Triebwerk",
            Part::Wing => "Flügel",
        }
    }

    /// The code used in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Part::Blaster => "blaster",
            Part::Lance => "lanze",
            Part::Rocket => "rakete",
            Part::Flak => "flak",
            Part::Shield => "schild",
            Part::Armour => "panzer",
            Part::Drive => "trieb",
            Part::Wing => "fluegel",
        }
    }

    /// The part of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Part::ALL.iter().copied().find(|part| part.code() == code)
    }

    /// The damage of one part per size, if it is a weapon.
    #[must_use]
    pub fn damage(self, rules: Rules<'_>) -> i64 {
        match self {
            Part::Blaster => rules.value(Param::FleetsBlasterDamage),
            Part::Lance => rules.value(Param::FleetsLanceDamage),
            Part::Rocket => rules.value(Param::FleetsRocketDamage),
            Part::Flak => rules.value(Param::FleetsFlakDamage),
            Part::Shield | Part::Armour | Part::Drive | Part::Wing => 0,
        }
    }

    /// The Adamant of one part per size.
    #[must_use]
    pub fn cost(self, rules: Rules<'_>) -> i64 {
        rules.value(match self {
            Part::Blaster => Param::FleetsBlasterCost,
            Part::Lance => Param::FleetsLanceCost,
            Part::Rocket => Param::FleetsRocketCost,
            Part::Flak => Param::FleetsFlakCost,
            Part::Shield => Param::FleetsShieldCost,
            Part::Armour => Param::FleetsArmourCost,
            Part::Drive => Param::FleetsDriveCost,
            Part::Wing => Param::FleetsWingCost,
        })
    }
}

/// The parts of a design by count.
pub type Parts = BTreeMap<Part, i64>;

/// What a ship of a design can do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Damage per battle round.
    pub attack: i64,
    /// Shield, renewed every round.
    pub shield: i64,
    /// Hits it takes before it is lost.
    pub structure: i64,
    /// Map units per hour.
    pub speed: i64,
    /// Adamant and Psikristall of one ship.
    pub price: Price,
    /// Time in the shipyard.
    pub build_ms: i64,
}

/// A design of a realm, or the standard of a hull.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Design {
    /// Whose it is.
    pub owner: crate::PlayerId,
    /// The name.
    pub name: String,
    /// The hull.
    pub hull: Hull,
    /// The parts.
    pub parts: Parts,
    /// When the development was paid; `None` while it is a draft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordered: Option<GameMs>,
    /// When the development is done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready: Option<GameMs>,
}

impl Design {
    /// Whether a shipyard may build it at `moment`.
    #[must_use]
    pub fn buildable(&self, moment: GameMs) -> bool {
        self.ready.is_some_and(|ready| ready <= moment)
    }
}

/// The count of `part` in `parts`.
#[must_use]
pub fn count(parts: &Parts, part: Part) -> i64 {
    parts.get(&part).copied().unwrap_or_default()
}

/// What a ship of `hull` with `parts` can do.
#[must_use]
pub fn stats(hull: Hull, parts: &Parts, rules: Rules<'_>) -> Stats {
    let size = hull.size(rules);
    let attack: i64 = parts
        .iter()
        .map(|(part, many)| part.damage(rules).saturating_mul(*many))
        .sum::<i64>()
        .saturating_mul(size);
    let shield = count(parts, Part::Shield)
        .saturating_mul(rules.value(Param::FleetsShieldValue))
        .saturating_mul(size);
    let structure = hull.structure(rules).saturating_add(
        count(parts, Part::Armour)
            .saturating_mul(rules.value(Param::FleetsArmourValue))
            .saturating_mul(size),
    );
    let total: i64 = parts.values().sum();
    let over = (total - hull.slots(rules)).max(0);
    let share = (PER_MILLE
        + count(parts, Part::Drive).saturating_mul(rules.value(Param::FleetsDriveBoost))
        + count(parts, Part::Wing).saturating_mul(rules.value(Param::FleetsWingBoost))
        - over.saturating_mul(rules.value(Param::FleetsOverloadDrag)))
    .max(rules.value(Param::FleetsSpeedFloor));
    let speed = hull.speed(rules).saturating_mul(share) / PER_MILLE;
    let adamant = hull.cost(rules).saturating_add(
        parts
            .iter()
            .map(|(part, many)| part.cost(rules).saturating_mul(*many))
            .sum::<i64>()
            .saturating_mul(size),
    );
    Stats {
        attack,
        shield,
        structure,
        speed,
        price: Price {
            adamant,
            psikristall: adamant.saturating_mul(rules.value(Param::FleetsPsikristallShare)) / PER_MILLE,
        },
        build_ms: hull.build_ms(rules),
    }
}

/// How a design differs from the standard of its hull: part and change.
#[must_use]
pub fn changes(hull: Hull, parts: &Parts, rules: Rules<'_>) -> Vec<(Part, i64)> {
    let standard = hull.standard(rules);
    Part::ALL
        .iter()
        .map(|part| (*part, count(parts, *part) - count(&standard, *part)))
        .filter(|(_, change)| *change != 0)
        .collect()
}

/// The price and the time of developing a design.
#[must_use]
pub fn development(hull: Hull, parts: &Parts, rules: Rules<'_>) -> (Price, i64) {
    let changed: i64 = changes(hull, parts, rules).iter().map(|(_, change)| change.abs()).sum();
    let adamant = rules
        .value(Param::FleetsDesignCost)
        .saturating_add(changed.saturating_mul(rules.value(Param::FleetsDesignCostChange)));
    let span = rules
        .value(Param::FleetsDesignMs)
        .saturating_add(changed.saturating_mul(rules.value(Param::FleetsDesignMsChange)));
    (
        Price {
            adamant,
            psikristall: adamant.saturating_mul(rules.value(Param::FleetsPsikristallShare)) / PER_MILLE,
        },
        span,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(settings: &Settings) -> Rules<'_> {
        Rules {
            settings,
            moment: GameMs(0),
        }
    }

    #[test]
    fn codes_and_names_go_both_ways() {
        for hull in Hull::ALL {
            assert_eq!(Hull::from_code(hull.code()), Some(*hull));
            assert_ne!(hull.label(), "");
        }
        for part in Part::ALL {
            assert_eq!(Part::from_code(part.code()), Some(*part));
            assert_ne!(part.label(), "");
        }
        assert_eq!(Hull::from_code("xx"), None);
        assert_eq!(Part::from_code("xx"), None);
        assert!(Hull::Cathedral.is_capital() && Hull::Mothership.is_capital());
        assert!(!Hull::Interceptor.is_capital() && !Hull::Frigate.is_capital() && !Hull::Hunter.is_capital());
    }

    #[test]
    fn the_standard_interceptor_has_the_values_of_the_study() {
        let settings = Settings::defaults();
        let rules = rules(&settings);
        let parts = Hull::Interceptor.standard(rules);
        assert_eq!(
            parts,
            Parts::from([(Part::Blaster, 2), (Part::Drive, 1), (Part::Wing, 2)])
        );
        let stats = stats(Hull::Interceptor, &parts, rules);
        assert_eq!(
            stats,
            Stats {
                attack: 16,
                shield: 0,
                structure: 400,
                speed: 1500 * (1000 + 150 + 2 * 80 - 60) / 1000,
                price: Price {
                    adamant: 900 + 2 * 300 + 1200 + 2 * 500,
                    psikristall: 3700 * 300 / 1000
                },
                build_ms: 60_000
            }
        );
        assert_eq!(changes(Hull::Interceptor, &parts, rules), vec![]);
        let (price, span) = development(Hull::Interceptor, &parts, rules);
        assert_eq!((price.adamant, span), (2000, 3_600_000));
    }

    #[test]
    fn every_hull_has_a_standard_with_a_drive() {
        let settings = Settings::defaults();
        for hull in Hull::ALL {
            let parts = hull.standard(rules(&settings));
            assert!(count(&parts, Part::Drive) > 0, "{hull:?}");
            let stats = stats(*hull, &parts, rules(&settings));
            assert!(stats.speed > 0 && stats.structure > 0 && stats.price.adamant > 0);
        }
        let mut none = Settings::defaults();
        none.change(Param::FleetsStandardInterceptorWing, 0, GameMs(0), true)
            .unwrap();
        assert_eq!(count(&Hull::Interceptor.standard(rules(&none)), Part::Wing), 0);
        assert!(!Hull::Interceptor.standard(rules(&none)).contains_key(&Part::Wing));
    }

    #[test]
    fn parts_change_the_values() {
        let settings = Settings::defaults();
        let rules = rules(&settings);
        let size = 4;
        let parts = Parts::from([
            (Part::Lance, 1),
            (Part::Rocket, 1),
            (Part::Flak, 1),
            (Part::Shield, 2),
            (Part::Armour, 3),
            (Part::Drive, 1),
        ]);
        let stats = stats(Hull::Frigate, &parts, rules);
        assert_eq!(stats.attack, (40 + 22 + 3) * size);
        assert_eq!(stats.shield, 2 * 100 * size);
        assert_eq!(stats.structure, 2700 + 3 * 120 * size);
        // 9 parts on 6 slots: 3 over
        assert_eq!(stats.speed, 1000 * (1000 + 150 - 3 * 60) / 1000);
        assert_eq!(
            stats.price.adamant,
            9000 + (1800 + 900 + 500 + 2 * 1600 + 3 * 700 + 1200) * size
        );
        assert_eq!(stats.build_ms, 300_000);
    }

    #[test]
    fn speed_never_falls_below_the_floor() {
        let settings = Settings::defaults();
        let rules = rules(&settings);
        let heavy = Parts::from([(Part::Armour, 40)]);
        assert_eq!(stats(Hull::Interceptor, &heavy, rules).speed, 1500 * 200 / 1000);
    }

    #[test]
    fn the_stachelschwein_costs_its_changes() {
        let settings = Settings::defaults();
        let rules = rules(&settings);
        let parts = Parts::from([(Part::Blaster, 20), (Part::Drive, 1)]);
        assert_eq!(
            changes(Hull::Interceptor, &parts, rules),
            vec![(Part::Blaster, 18), (Part::Wing, -2)]
        );
        let (price, span) = development(Hull::Interceptor, &parts, rules);
        assert_eq!(price.adamant, 2000 + 20 * 150);
        assert_eq!(price.psikristall, 5000 * 300 / 1000);
        assert_eq!(span, 3_600_000 + 20 * 600_000);
    }

    #[test]
    fn a_design_is_buildable_once_developed() {
        let mut design = Design {
            owner: crate::PlayerId(1),
            name: "Stachelschwein".to_owned(),
            hull: Hull::Interceptor,
            parts: Parts::new(),
            ordered: None,
            ready: None,
        };
        assert!(!design.buildable(GameMs(10)));
        design.ready = Some(GameMs(10));
        assert!(!design.buildable(GameMs(9)));
        assert!(design.buildable(GameMs(10)));
    }

    /// Red (belts part 2): the Bergungsschiff is a hull every yard builds,
    /// with code `bs`, unarmed, not a capital ship.
    #[test]
    fn the_salvage_ship_is_a_hull_of_the_yards() {
        let settings = Settings::defaults();
        assert_eq!(Hull::Salvage.label(), "Bergungsschiff");
        assert_eq!(Hull::Salvage.code(), "bs");
        assert!(Hull::ALL.contains(&Hull::Salvage), "every yard offers it");
        assert_eq!(Hull::from_code("bs"), Some(Hull::Salvage));
        assert!(!Hull::Salvage.is_capital());
        let parts = Hull::Salvage.standard(rules(&settings));
        let stats = stats(Hull::Salvage, &parts, rules(&settings));
        assert_eq!(stats.attack, 0, "a salvage ship carries no weapon");
        assert!(stats.speed > 0 && stats.structure > 0 && stats.price.adamant > 0);
    }

    #[test]
    fn parts_have_german_names() {
        let names: Vec<&str> = Part::ALL.iter().map(|part| part.label()).collect();
        assert_eq!(
            names,
            [
                "Blaster",
                "Lichtlanze",
                "Raketenwerfer",
                "Flak",
                "Schildgenerator",
                "Panzerplatte",
                "Triebwerk",
                "Flügel"
            ]
        );
    }
}
