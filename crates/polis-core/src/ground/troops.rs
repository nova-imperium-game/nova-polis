//! Troops of the ground war: five classes, three parts per regiment (weapon,
//! armour, gear) and the designs a player makes from them (§81). The values
//! of a regiment follow from its class and parts, all numbers from
//! `params.toml` (okf/features/ground-war.md).

use polis_config::{GameMs, Param, Settings};

use crate::universe::{PER_MILLE, Price};
use crate::world::PlayerId;

/// The class of a regiment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TroopClass {
    /// Holds the line and seeks close combat.
    Infantry,
    /// Fire from the second row.
    Marksmen,
    /// Heavy machines, slow and hard onto stop.
    Walker,
    /// Fast; for the flank and against everything that shoots.
    Riders,
    /// Hits across the field, lost in close combat.
    Battery,
}

/// The numbers of a class, read for one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClassValues {
    /// Men of a full regiment.
    pub soldiers: i64,
    /// Hit points per man.
    pub toughness: i64,
    /// Damage per man and round, in ‰ of a hit point.
    pub attack: i64,
    /// Less damage taken, in ‰.
    pub defence: i64,
    /// Morale at the start of a battle.
    pub morale: i64,
    /// What a regiment costs before its parts.
    pub price: Price,
}

impl TroopClass {
    /// Every class, in a fixed order.
    pub const ALL: &[TroopClass] = &[
        TroopClass::Infantry,
        TroopClass::Marksmen,
        TroopClass::Walker,
        TroopClass::Riders,
        TroopClass::Battery,
    ];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            TroopClass::Infantry => "Sturminfanterie",
            TroopClass::Marksmen => "Schützen",
            TroopClass::Walker => "Servitor-Läufer",
            TroopClass::Riders => "Schwebereiter",
            TroopClass::Battery => "Geschützbatterie",
        }
    }

    /// The short code of the windows.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            TroopClass::Infantry => "inf",
            TroopClass::Marksmen => "sch",
            TroopClass::Walker => "lau",
            TroopClass::Riders => "swb",
            TroopClass::Battery => "art",
        }
    }

    /// The class with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|class| class.code() == code)
    }

    /// Whether it fights from range (fires from the first round on).
    #[must_use]
    pub fn ranged(self) -> bool {
        matches!(self, TroopClass::Marksmen | TroopClass::Battery)
    }

    /// The classes this one beats: it deals `ground.counter_permille` more onto them.
    #[must_use]
    pub fn beats(self) -> &'static [TroopClass] {
        match self {
            TroopClass::Infantry => &[TroopClass::Marksmen],
            TroopClass::Marksmen => &[TroopClass::Walker],
            TroopClass::Walker => &[TroopClass::Infantry],
            TroopClass::Riders => &[TroopClass::Marksmen, TroopClass::Battery],
            TroopClass::Battery => &[],
        }
    }

    fn params(self) -> &'static [Param] {
        match self {
            TroopClass::Infantry => &[
                Param::GroundInfantryMen,
                Param::GroundInfantryToughness,
                Param::GroundInfantryAttack,
                Param::GroundInfantryDefence,
                Param::GroundInfantryMorale,
                Param::GroundInfantryAdamant,
                Param::GroundInfantryPsikristall,
            ],
            TroopClass::Marksmen => &[
                Param::GroundMarksmenMen,
                Param::GroundMarksmenToughness,
                Param::GroundMarksmenAttack,
                Param::GroundMarksmenDefence,
                Param::GroundMarksmenMorale,
                Param::GroundMarksmenAdamant,
                Param::GroundMarksmenPsikristall,
            ],
            TroopClass::Walker => &[
                Param::GroundWalkerMen,
                Param::GroundWalkerToughness,
                Param::GroundWalkerAttack,
                Param::GroundWalkerDefence,
                Param::GroundWalkerMorale,
                Param::GroundWalkerAdamant,
                Param::GroundWalkerPsikristall,
            ],
            TroopClass::Riders => &[
                Param::GroundRidersMen,
                Param::GroundRidersToughness,
                Param::GroundRidersAttack,
                Param::GroundRidersDefence,
                Param::GroundRidersMorale,
                Param::GroundRidersAdamant,
                Param::GroundRidersPsikristall,
            ],
            TroopClass::Battery => &[
                Param::GroundBatteryMen,
                Param::GroundBatteryToughness,
                Param::GroundBatteryAttack,
                Param::GroundBatteryDefence,
                Param::GroundBatteryMorale,
                Param::GroundBatteryAdamant,
                Param::GroundBatteryPsikristall,
            ],
        }
    }

    /// The numbers of the class at `moment`.
    #[must_use]
    pub fn values(self, settings: &Settings, moment: GameMs) -> ClassValues {
        let numbers: Vec<i64> = self
            .params()
            .iter()
            .map(|param| settings.value(*param, moment))
            .collect();
        match numbers.as_slice() {
            [soldiers, toughness, attack, defence, morale, adamant, psikristall] => ClassValues {
                soldiers: *soldiers,
                toughness: *toughness,
                attack: *attack,
                defence: *defence,
                morale: *morale,
                price: Price {
                    adamant: *adamant,
                    psikristall: *psikristall,
                },
            },
            _ => ClassValues::default(),
        }
    }
}

/// The weapon of a regiment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Weapon {
    /// No change.
    Standard,
    /// More attack, dearer.
    Heavy,
    /// More damage in the first round the regiment fights.
    Precise,
}

/// The armour of a regiment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Armour {
    /// Less protection, cheaper.
    Light,
    /// No change.
    Standard,
    /// More protection, dearer.
    Heavy,
}

/// The gear of a regiment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Gear {
    /// More morale.
    Banner,
    /// Less damage from fire.
    Smoke,
    /// A share of the losses returns after the battle.
    Medic,
}

impl Weapon {
    /// Every weapon.
    pub const ALL: &[Weapon] = &[Weapon::Standard, Weapon::Heavy, Weapon::Precise];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Weapon::Standard => "Standardwaffe",
            Weapon::Heavy => "Schwere Waffe",
            Weapon::Precise => "Präzisionswaffe",
        }
    }

    /// The code of the windows.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Weapon::Standard => "std",
            Weapon::Heavy => "schwer",
            Weapon::Precise => "praez",
        }
    }
}

impl Armour {
    /// Every armour.
    pub const ALL: &[Armour] = &[Armour::Light, Armour::Standard, Armour::Heavy];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Armour::Light => "Leichte Panzerung",
            Armour::Standard => "Standardpanzerung",
            Armour::Heavy => "Schwere Panzerung",
        }
    }

    /// The code of the windows.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Armour::Light => "leicht",
            Armour::Standard => "std",
            Armour::Heavy => "schwer",
        }
    }
}

impl Gear {
    /// Every gear.
    pub const ALL: &[Gear] = &[Gear::Banner, Gear::Smoke, Gear::Medic];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Gear::Banner => "Feldzeichen",
            Gear::Smoke => "Rauchwerfer",
            Gear::Medic => "Feldsanitäter",
        }
    }

    /// The code of the windows.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Gear::Banner => "banner",
            Gear::Smoke => "rauch",
            Gear::Medic => "sani",
        }
    }
}

/// A regiment as a player designed it: a class and three parts.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Design {
    /// Whose design; `None` for the militia of a world without a lord.
    pub owner: Option<PlayerId>,
    /// The name.
    pub name: String,
    /// The class.
    pub class: TroopClass,
    /// The weapon.
    pub weapon: Weapon,
    /// The armour.
    pub armour: Armour,
    /// The gear.
    pub gear: Gear,
}

/// What a regiment of a design fights with, read for one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    /// The class.
    pub class: TroopClass,
    /// Men of a full regiment.
    pub soldiers: i64,
    /// Hit points per man.
    pub toughness: i64,
    /// Damage per man and round in ‰ of a hit point.
    pub attack: i64,
    /// Bonus in ‰ in the first round it fights (precision weapon).
    pub first_strike: i64,
    /// Less damage taken in ‰.
    pub defence: i64,
    /// Less damage from fire in ‰ (smoke gear).
    pub cover: i64,
    /// Morale at the start.
    pub morale: i64,
    /// Share of the losses that returns after the battle in ‰ (medic).
    pub heal: i64,
    /// The price of a regiment.
    pub price: Price,
}

/// `value` changed by `permille` (‰): 1000 + 250 makes it a quarter more.
#[must_use]
pub fn scaled(value: i64, permille: i64) -> i64 {
    value.saturating_mul(PER_MILLE.saturating_add(permille)) / PER_MILLE
}

impl Design {
    /// The values of a regiment of this design at `moment`.
    #[must_use]
    pub fn stats(&self, settings: &Settings, moment: GameMs) -> Stats {
        let value = |param| settings.value(param, moment);
        let base = self.class.values(settings, moment);
        let mut cost = 0;
        let mut attack = base.attack;
        let mut first_strike = 0;
        match self.weapon {
            Weapon::Standard => {}
            Weapon::Heavy => {
                attack = scaled(attack, value(Param::GroundHeavyWeaponAttackPermille));
                cost += value(Param::GroundHeavyWeaponCostPermille);
            }
            Weapon::Precise => {
                first_strike = value(Param::GroundPreciseWeaponFirstPermille);
                cost += value(Param::GroundPreciseWeaponCostPermille);
            }
        }
        let mut defence = base.defence;
        match self.armour {
            Armour::Light => {
                defence = scaled(defence, -value(Param::GroundLightArmourDefencePermille));
                cost -= value(Param::GroundLightArmourSavingPermille);
            }
            Armour::Standard => {}
            Armour::Heavy => {
                defence = scaled(defence, value(Param::GroundHeavyArmourDefencePermille));
                cost += value(Param::GroundHeavyArmourCostPermille);
            }
        }
        let (mut morale, mut cover, mut heal) = (base.morale, 0, 0);
        match self.gear {
            Gear::Banner => {
                morale += value(Param::GroundBannerMorale);
                cost += value(Param::GroundBannerCostPermille);
            }
            Gear::Smoke => {
                cover = value(Param::GroundSmokeGearCoverPermille);
                cost += value(Param::GroundSmokeGearCostPermille);
            }
            Gear::Medic => {
                heal = value(Param::GroundMedicReturnPermille);
                cost += value(Param::GroundMedicCostPermille);
            }
        }
        Stats {
            class: self.class,
            soldiers: base.soldiers,
            toughness: base.toughness,
            attack,
            first_strike,
            defence,
            cover,
            morale,
            heal,
            price: Price {
                adamant: scaled(base.price.adamant, cost).max(0),
                psikristall: scaled(base.price.psikristall, cost).max(0),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn design(class: TroopClass, weapon: Weapon, armour: Armour, gear: Gear) -> Design {
        Design {
            owner: Some(PlayerId(1)),
            name: "Probe".to_owned(),
            class,
            weapon,
            armour,
            gear,
        }
    }

    #[test]
    fn the_class_gives_the_base_values() {
        let settings = Settings::defaults();
        let values = TroopClass::Walker.values(&settings, GameMs(0));
        assert_eq!(
            values,
            ClassValues {
                soldiers: 10,
                toughness: 14,
                attack: 4000,
                defence: 500,
                morale: 85,
                price: Price {
                    adamant: 2600,
                    psikristall: 900
                }
            }
        );
        for class in TroopClass::ALL {
            assert_eq!(TroopClass::from_code(class.code()), Some(*class));
            assert_ne!(class.label(), "");
            let values = class.values(&settings, GameMs(0));
            assert!(values.soldiers > 0 && values.attack > 0, "{class:?}");
        }
        assert_eq!(TroopClass::from_code("x"), None);
        let marks = TroopClass::Marksmen.values(&settings, GameMs(0));
        assert_eq!((marks.soldiers, marks.toughness, marks.attack), (90, 1, 350));
        assert_eq!((marks.defence, marks.morale), (150, 50));
        assert_eq!(TroopClass::Infantry.values(&settings, GameMs(0)).soldiers, 120);
        assert_eq!(TroopClass::Riders.values(&settings, GameMs(0)).toughness, 2);
        assert_eq!(TroopClass::Battery.values(&settings, GameMs(0)).attack, 9000);
    }

    #[test]
    fn who_beats_whom() {
        assert!(TroopClass::Infantry.beats().contains(&TroopClass::Marksmen));
        assert!(TroopClass::Marksmen.beats().contains(&TroopClass::Walker));
        assert!(TroopClass::Walker.beats().contains(&TroopClass::Infantry));
        assert_eq!(TroopClass::Riders.beats(), &[TroopClass::Marksmen, TroopClass::Battery]);
        assert_eq!(TroopClass::Battery.beats(), &[] as &[TroopClass]);
        assert!(TroopClass::Marksmen.ranged() && TroopClass::Battery.ranged());
        assert!(!TroopClass::Infantry.ranged() && !TroopClass::Riders.ranged() && !TroopClass::Walker.ranged());
    }

    #[test]
    fn the_parts_change_values_and_price() {
        let settings = Settings::defaults();
        let moment = GameMs(0);
        let plain =
            design(TroopClass::Infantry, Weapon::Standard, Armour::Standard, Gear::Banner).stats(&settings, moment);
        assert_eq!(plain.attack, 300);
        assert_eq!(plain.defence, 300);
        assert_eq!(plain.morale, 75);
        assert_eq!((plain.first_strike, plain.cover, plain.heal), (0, 0, 0));
        assert_eq!(
            plain.price,
            Price {
                adamant: 945,
                psikristall: 210
            }
        );
        let heavy = design(TroopClass::Infantry, Weapon::Heavy, Armour::Heavy, Gear::Smoke).stats(&settings, moment);
        assert_eq!(heavy.attack, 375);
        assert_eq!(heavy.defence, 390);
        assert_eq!(heavy.morale, 60);
        assert_eq!(heavy.cover, 250);
        // 1000 + 200 + 250 + 100 ‰
        assert_eq!(
            heavy.price,
            Price {
                adamant: 1395,
                psikristall: 310
            }
        );
        let light = design(TroopClass::Marksmen, Weapon::Precise, Armour::Light, Gear::Medic).stats(&settings, moment);
        assert_eq!(light.first_strike, 250);
        assert_eq!(light.defence, 120);
        assert_eq!(light.heal, 250);
        assert_eq!(light.attack, 350);
        // 1000 + 150 - 100 + 100 ‰
        assert_eq!(
            light.price,
            Price {
                adamant: 805,
                psikristall: 575
            }
        );
        assert_eq!(
            (light.soldiers, light.toughness, light.class),
            (90, 1, TroopClass::Marksmen)
        );
    }

    #[test]
    fn a_price_never_goes_below_zero() {
        let mut settings = Settings::defaults();
        settings
            .change(Param::GroundLightArmourSavingPermille, 1000, GameMs(0), true)
            .unwrap();
        settings
            .change(Param::GroundMedicCostPermille, 0, GameMs(0), true)
            .unwrap();
        settings
            .change(Param::GroundPreciseWeaponCostPermille, 0, GameMs(0), true)
            .unwrap();
        let mut cheap = design(TroopClass::Infantry, Weapon::Precise, Armour::Light, Gear::Medic);
        assert_eq!(cheap.stats(&settings, GameMs(0)).price, Price::default());
        settings
            .change(Param::GroundLightArmourSavingPermille, 0, GameMs(5), true)
            .unwrap();
        cheap.class = TroopClass::Battery;
        assert_eq!(
            cheap.stats(&settings, GameMs(5)).price,
            Price {
                adamant: 2200,
                psikristall: 1600
            }
        );
    }

    #[test]
    fn the_parts_have_names_and_codes() {
        for weapon in Weapon::ALL {
            assert!(!weapon.label().is_empty() && !weapon.code().is_empty());
        }
        for armour in Armour::ALL {
            assert!(!armour.label().is_empty() && !armour.code().is_empty());
        }
        for gear in Gear::ALL {
            assert!(!gear.label().is_empty() && !gear.code().is_empty());
        }
        assert_eq!(Weapon::Heavy.label(), "Schwere Waffe");
        assert_eq!(Armour::Heavy.code(), "schwer");
        assert_eq!(Gear::Medic.label(), "Feldsanitäter");
        assert_eq!(scaled(1000, 250), 1250);
        assert_eq!(scaled(1000, -200), 800);
    }

    #[test]
    fn every_part_has_its_german_name_and_code() {
        let classes: Vec<(&str, &str)> = TroopClass::ALL
            .iter()
            .map(|class| (class.label(), class.code()))
            .collect();
        assert_eq!(
            classes,
            [
                ("Sturminfanterie", "inf"),
                ("Schützen", "sch"),
                ("Servitor-Läufer", "lau"),
                ("Schwebereiter", "swb"),
                ("Geschützbatterie", "art"),
            ]
        );
        let weapons: Vec<(&str, &str)> = Weapon::ALL.iter().map(|part| (part.label(), part.code())).collect();
        assert_eq!(
            weapons,
            [
                ("Standardwaffe", "std"),
                ("Schwere Waffe", "schwer"),
                ("Präzisionswaffe", "praez")
            ]
        );
        let armours: Vec<(&str, &str)> = Armour::ALL.iter().map(|part| (part.label(), part.code())).collect();
        assert_eq!(
            armours,
            [
                ("Leichte Panzerung", "leicht"),
                ("Standardpanzerung", "std"),
                ("Schwere Panzerung", "schwer")
            ]
        );
        let gears: Vec<(&str, &str)> = Gear::ALL.iter().map(|part| (part.label(), part.code())).collect();
        assert_eq!(
            gears,
            [
                ("Feldzeichen", "banner"),
                ("Rauchwerfer", "rauch"),
                ("Feldsanitäter", "sani")
            ]
        );
    }
}
