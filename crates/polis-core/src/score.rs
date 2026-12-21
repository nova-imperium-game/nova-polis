//! The score of a realm (okf/architecture/round-and-clock.md: „A rank or
//! winner card needs points“).
//!
//! **[V]** After the highscore categories of the classic game: points for the
//! Adamant and Psikristall built into the facilities of the own worlds, for
//! every level of research and Astronomie and for every ship. Unlike the
//! classic game the categories add up to one total, so the simulation and a
//! winner card have one number to rank by. Every rate is a number of the
//! admin panel (`score.*`). The score reads the world as it stands: advance it
//! to the moment first (`World::advance`, `World::as_of`).

use polis_config::{GameMs, Param, Settings};

use crate::universe::{Good, Price};
use crate::world::{PlayerId, World};

/// A median sits after half of the sorted values.
const HALVES: usize = 1 + 1;

/// The points of a realm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Points {
    /// Economy and military together.
    pub total: i64,
    /// The resources built into facilities, and the levels of research.
    pub economy: i64,
    /// The ships.
    pub military: i64,
}

/// The points of `player` at `moment`; `None` for a player not in the round.
#[must_use]
pub fn points(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Option<Points> {
    world.players.get(&player)?;
    let built = world
        .universe
        .planets
        .values()
        .filter(|planet| planet.owner == Some(player))
        .fold(Price::default(), |total, planet| {
            let price = planet.invested(settings, moment);
            Price {
                adamant: total.adamant.saturating_add(price.adamant),
                psikristall: total.psikristall.saturating_add(price.psikristall),
            }
        });
    let home = world.players.get(&player)?.home.invested(settings, moment);
    let per_point = settings.value(Param::ScoreResourcesPerPoint, moment).max(1);
    let studies = world.research.studies_of(player);
    let levels = i64::try_from(studies.done.len())
        .unwrap_or(i64::MAX)
        .saturating_add(studies.astronomy);
    let economy = built
        .adamant
        .saturating_add(built.psikristall)
        .saturating_add(home)
        .checked_div(per_point)
        .unwrap_or_default()
        .saturating_add(levels.saturating_mul(settings.value(Param::ScorePerResearchLevel, moment)));
    let ships: i64 = world
        .navy
        .fleets_of(player)
        .map(|(_, fleet)| fleet.size())
        .fold(0, i64::saturating_add);
    let military = ships.saturating_mul(settings.value(Param::ScorePerShip, moment));
    Some(Points {
        total: economy.saturating_add(military),
        economy,
        military,
    })
}

/// The Adamant and Psikristall in stock on the worlds of `player`.
#[must_use]
pub fn wealth(world: &World, player: PlayerId) -> i64 {
    world
        .universe
        .planets
        .values()
        .filter(|planet| planet.owner == Some(player))
        .map(|planet| {
            planet
                .stock_of(Good::Adamant)
                .saturating_add(planet.stock_of(Good::Psikristall))
        })
        .fold(0, i64::saturating_add)
}

/// The median of the wealth of all players of the round, the upper middle of
/// an even count (as `polis_sim::kpi`); 0 without players.
#[must_use]
pub fn median_wealth(world: &World, _settings: &Settings, _moment: GameMs) -> i64 {
    let mut stocks: Vec<i64> = world.players.keys().map(|player| wealth(world, *player)).collect();
    stocks.sort_unstable();
    stocks.get(stocks.len() / HALVES).copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Param;
    use crate::fleets::battle::Focus;
    use crate::fleets::design::Hull;
    use crate::fleets::{Fleet, Model, Stance, Task};
    use crate::research::Tech;
    use crate::universe::Good;
    use crate::universe::{Facility, Place, Planet, PlanetKind, Price};
    use crate::world::{Command, EventKind};

    const LEA: PlayerId = PlayerId(1);
    const TOM: PlayerId = PlayerId(2);
    const NOW: GameMs = GameMs(5);

    fn place(position: u32) -> Place {
        Place {
            galaxy: 1,
            system: 1,
            position,
        }
    }

    /// Settings whose new realms start without facilities, so that nothing
    /// is built before the test builds it.
    fn bare_settings() -> Settings {
        let mut settings = Settings::defaults();
        settings
            .change(Param::WorldsStartExtractorLevel, 0, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::WorldsStartCathedralLevel, 0, GameMs(0), false)
            .unwrap();
        settings
    }

    fn join(world: &mut World, settings: &Settings, name: &str) {
        world
            .apply(settings, NOW, &Command::Join { name: name.to_owned() })
            .unwrap();
    }

    /// A round of Lea and Tom whose realms start without facilities.
    fn bare_round() -> (World, Settings) {
        let settings = bare_settings();
        let mut world = World::default();
        join(&mut world, &settings, "Lea");
        join(&mut world, &settings, "Tom");
        (world, settings)
    }

    /// A world without universe: the given players, no worlds.
    fn seated(players: &[PlayerId]) -> World {
        let mut world = World::default();
        for (index, player) in players.iter().enumerate() {
            world.players.insert(
                *player,
                crate::world::Player {
                    name: format!("Reich {index}"),
                    joined: GameMs(0),
                    home: crate::HomeWorld::default(),
                    capital: None,
                },
            );
        }
        world
    }

    /// Gives `owner` a world at `position` with these facility levels and
    /// this stock of Adamant and Psikristall.
    fn own(world: &mut World, owner: PlayerId, position: u32, levels: &[(Facility, i64)], stock: (i64, i64)) {
        let mut planet = Planet::unclaimed(format!("Welt {position}"), PlanetKind::Normal, 0, 1);
        planet.owner = Some(owner);
        planet.facilities = levels.iter().copied().collect();
        planet.stock.insert(Good::Adamant, stock.0);
        planet.stock.insert(Good::Psikristall, stock.1);
        world.universe.planets.insert(place(position), planet);
    }

    fn station(world: &mut World, owner: PlayerId, ships: &[(Hull, i64)]) {
        let models = ships
            .iter()
            .map(|(hull, count)| (Model::Standard(*hull), *count))
            .collect();
        world.navy.add_fleet(Fleet {
            owner,
            name: "Flotte".to_owned(),
            home: place(1),
            place: place(1),
            ships: models,
            stance: Stance::Hold,
            focus: Focus::Small,
            commander: None,
            task: Task::Idle,
        });
    }

    /// Settings where one level of a facility costs `adamant` and nothing
    /// else, and does not grow.
    fn flat_price(adamant: i64) -> Settings {
        let mut settings = Settings::defaults();
        settings
            .change(Param::WorldsFacilityCostAdamant, adamant, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::WorldsFacilityCostPsikristall, 0, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::WorldsFacilityCostGrowth, 0, GameMs(0), false)
            .unwrap();
        settings
    }

    fn total(world: &World, settings: &Settings, player: PlayerId) -> i64 {
        points(world, settings, NOW, player)
            .expect("a player of the round")
            .total
    }

    #[test]
    fn the_rates_are_numbers_of_the_admin_panel() {
        for (param, default) in [
            (Param::ScoreResourcesPerPoint, 1000),
            (Param::ScorePerResearchLevel, 1),
            (Param::ScorePerShip, 1),
        ] {
            let spec = param.spec();
            assert_eq!(spec.system, "score", "{param:?}");
            assert!(spec.live, "{param:?} may change in a running round");
            assert_eq!(spec.default, default, "{param:?}");
        }
        assert!(
            Param::ScoreResourcesPerPoint.spec().lowest >= 1,
            "a point never costs nothing: no division by zero"
        );
    }

    #[test]
    fn an_unknown_player_has_no_points() {
        let (world, settings) = bare_round();
        assert_eq!(points(&world, &settings, NOW, PlayerId(9)), None);
        assert_eq!(world.score(&settings, NOW, PlayerId(9)), None);
    }

    #[test]
    fn a_realm_without_anything_built_has_zero_points() {
        let (world, settings) = bare_round();
        assert_eq!(points(&world, &settings, NOW, LEA), Some(Points::default()));
        assert_eq!(world.score(&settings, NOW, LEA), Some(0));
        let empty = seated(&[LEA]);
        assert_eq!(
            points(&empty, &Settings::defaults(), NOW, LEA),
            Some(Points::default()),
            "a player without any world"
        );
    }

    #[test]
    fn the_facilities_a_realm_starts_with_count() {
        // start: three extractors on level 1 (1000 + 500 each) and the
        // Sonnenkathedrale on level 2 (1000 + 500, then 1150 + 575): 7725
        let settings = Settings::defaults();
        let mut world = World::default();
        join(&mut world, &settings, "Lea");
        let points = points(&world, &settings, NOW, LEA).unwrap();
        assert_eq!(
            points,
            Points {
                total: 7,
                economy: 7,
                military: 0
            }
        );
    }

    #[test]
    fn raising_a_mine_scores_its_price() {
        let (mut world, settings) = bare_round();
        let capital = world.players[&LEA].capital.unwrap();
        let raise = Command::Raise {
            player: LEA,
            world: capital,
            facility: Facility::AdamantDrill,
        };
        world.apply(&settings, NOW, &raise).unwrap();
        // 1000 Adamant + 500 Psikristall: one point
        assert_eq!(world.score(&settings, NOW, LEA), Some(1));
        assert!(world.score(&settings, NOW, LEA) > Some(0));
        assert_eq!(world.score(&settings, NOW, TOM), Some(0), "Tom built nothing");
    }

    #[test]
    fn the_mines_of_the_home_world_score_their_ore() {
        let (mut world, settings) = bare_round();
        let lea = world.players.get_mut(&LEA).unwrap();
        for _ in 0..10 {
            lea.home.mines += 1;
        }
        // 100 * 10 + 50 * (0 + 1 + .. + 9) = 3250 ore: three points
        assert_eq!(world.score(&settings, NOW, LEA), Some(3));
    }

    #[test]
    fn the_invested_price_is_what_the_raises_paid() {
        let (mut world, settings) = bare_round();
        let capital = world.players[&LEA].capital.unwrap();
        let mut paid = Price::default();
        for facility in [
            Facility::AdamantDrill,
            Facility::AdamantDrill,
            Facility::AdamantDrill,
            Facility::Vault,
            Facility::SunCathedral,
            Facility::SunCathedral,
        ] {
            let raise = Command::Raise {
                player: LEA,
                world: capital,
                facility,
            };
            let events = world.apply(&settings, NOW, &raise).unwrap();
            let EventKind::Raised { price, .. } = events.last().unwrap().kind else {
                panic!("raised")
            };
            paid.adamant += price.adamant;
            paid.psikristall += price.psikristall;
        }
        assert_eq!(world.universe.planets[&capital].invested(&settings, NOW), paid);
    }

    #[test]
    fn the_invested_price_grows_with_every_level() {
        let settings = Settings::defaults();
        let mut planet = Planet::unclaimed("Aurelia".to_owned(), PlanetKind::Normal, 0, 1);
        assert_eq!(planet.invested(&settings, NOW), Price::default());
        planet.facilities.insert(Facility::AdamantDrill, 1);
        assert_eq!(
            planet.invested(&settings, NOW),
            Price {
                adamant: 1000,
                psikristall: 500
            }
        );
        // levels 1, 2, 3: 1000, 1150, 1322 Adamant and 500, 575, 661 Psikristall
        planet.facilities.insert(Facility::AdamantDrill, 3);
        assert_eq!(
            planet.invested(&settings, NOW),
            Price {
                adamant: 3472,
                psikristall: 1736
            }
        );
        // a fourth level costs 1520 and 760
        planet.facilities.insert(Facility::AdamantDrill, 4);
        assert_eq!(
            planet.invested(&settings, NOW),
            Price {
                adamant: 4992,
                psikristall: 2496
            }
        );
        // every facility on its own: a Gewölbe on level 1 adds a first level
        planet.facilities.insert(Facility::Vault, 1);
        assert_eq!(
            planet.invested(&settings, NOW),
            Price {
                adamant: 5992,
                psikristall: 2996
            }
        );
        planet.facilities.insert(Facility::Vault, 0);
        assert_eq!(planet.invested(&settings, NOW).adamant, 4992, "level 0 is not built");
    }

    #[test]
    fn the_invested_price_follows_the_numbers_of_the_moment() {
        let mut settings = Settings::defaults();
        let mut planet = Planet::unclaimed("Aurelia".to_owned(), PlanetKind::Normal, 0, 1);
        planet.facilities.insert(Facility::PsiQuarry, 2);
        settings
            .change(Param::WorldsFacilityCostGrowth, 1000, GameMs(100), true)
            .unwrap();
        assert_eq!(
            planet.invested(&settings, GameMs(99)),
            Price {
                adamant: 2150,
                psikristall: 1075
            }
        );
        // the second level costs twice the first from then on
        assert_eq!(
            planet.invested(&settings, GameMs(100)),
            Price {
                adamant: 3000,
                psikristall: 1500
            }
        );
    }

    #[test]
    fn built_resources_round_down_to_points() {
        for (built, expected) in [(999, 0), (1000, 1), (1001, 1), (1999, 1), (2000, 2)] {
            let settings = flat_price(built);
            let mut world = seated(&[LEA]);
            own(&mut world, LEA, 1, &[(Facility::Vault, 1)], (0, 0));
            let points = points(&world, &settings, NOW, LEA).unwrap();
            assert_eq!(points.economy, expected, "{built} built");
            assert_eq!(points.total, expected, "{built} built");
        }
    }

    #[test]
    fn adamant_and_psikristall_add_up_before_rounding() {
        // 600 + 400 per level: neither alone makes a point, both together do
        let mut settings = flat_price(600);
        settings
            .change(Param::WorldsFacilityCostPsikristall, 400, GameMs(0), false)
            .unwrap();
        let mut world = seated(&[LEA]);
        own(&mut world, LEA, 1, &[(Facility::Vault, 1)], (0, 0));
        assert_eq!(total(&world, &settings, LEA), 1);
    }

    #[test]
    fn all_own_worlds_and_facilities_add_up_before_rounding() {
        // 500 per level on two worlds: no world alone makes a point
        let settings = flat_price(500);
        let mut world = seated(&[LEA]);
        own(&mut world, LEA, 1, &[(Facility::Vault, 1)], (0, 0));
        own(&mut world, LEA, 2, &[(Facility::SunCathedral, 1)], (0, 0));
        assert_eq!(total(&world, &settings, LEA), 1);
        own(
            &mut world,
            LEA,
            3,
            &[(Facility::AdamantDrill, 2), (Facility::PsiQuarry, 2)],
            (0, 0),
        );
        assert_eq!(total(&world, &settings, LEA), 3, "six levels of 500");
    }

    #[test]
    fn the_resources_per_point_are_a_live_number() {
        let mut settings = flat_price(1000);
        settings
            .change(Param::ScoreResourcesPerPoint, 250, GameMs(100), true)
            .unwrap();
        let mut world = seated(&[LEA]);
        own(&mut world, LEA, 1, &[(Facility::Vault, 3)], (0, 0));
        assert_eq!(points(&world, &settings, GameMs(99), LEA).unwrap().economy, 3);
        assert_eq!(points(&world, &settings, GameMs(100), LEA).unwrap().economy, 12);
    }

    #[test]
    fn foreign_and_free_worlds_do_not_count() {
        let settings = flat_price(1000);
        let mut world = seated(&[LEA, TOM]);
        own(&mut world, LEA, 1, &[(Facility::Vault, 2)], (5_000, 5_000));
        own(&mut world, TOM, 2, &[(Facility::Vault, 7)], (9_000, 9_000));
        let mut free = Planet::unclaimed("Frei".to_owned(), PlanetKind::Normal, 0, 1);
        free.facilities.insert(Facility::Vault, 9);
        world.universe.planets.insert(place(3), free);
        assert_eq!(total(&world, &settings, LEA), 2);
        assert_eq!(total(&world, &settings, TOM), 7);
    }

    #[test]
    fn the_stock_is_no_score() {
        let settings = Settings::defaults();
        let mut world = seated(&[LEA]);
        own(&mut world, LEA, 1, &[], (1_000_000, 1_000_000));
        assert_eq!(total(&world, &settings, LEA), 0);
    }

    #[test]
    fn every_level_of_research_and_astronomy_scores() {
        let mut settings = Settings::defaults();
        let mut world = seated(&[LEA, TOM]);
        let studies = world.research.realms.entry(LEA).or_default();
        studies.done.insert(Tech::Communication1);
        studies.done.insert(Tech::Communication2);
        studies.done.insert(Tech::PlasmaLore);
        studies.astronomy = 2;
        assert_eq!(
            points(&world, &settings, NOW, LEA),
            Some(Points {
                total: 5,
                economy: 5,
                military: 0
            })
        );
        assert_eq!(total(&world, &settings, TOM), 0, "Tom has no research");
        settings
            .change(Param::ScorePerResearchLevel, 3, GameMs(0), true)
            .unwrap();
        assert_eq!(total(&world, &settings, LEA), 15);
        settings
            .change(Param::ScorePerResearchLevel, 0, GameMs(0), true)
            .unwrap();
        assert_eq!(total(&world, &settings, LEA), 0);
    }

    #[test]
    fn a_running_research_does_not_score_yet() {
        let settings = Settings::defaults();
        let mut world = seated(&[LEA]);
        world.research.realms.entry(LEA).or_default().running = Some(crate::research::Running {
            project: crate::research::Project::Tech(Tech::Communication1),
            started: GameMs(0),
            finishes: GameMs(1_000_000),
            auto: false,
        });
        assert_eq!(total(&world, &settings, LEA), 0);
    }

    #[test]
    fn every_ship_of_every_own_fleet_scores() {
        let mut settings = Settings::defaults();
        let mut world = seated(&[LEA, TOM]);
        station(&mut world, LEA, &[(Hull::Interceptor, 3), (Hull::Frigate, 2)]);
        station(&mut world, LEA, &[(Hull::Cathedral, 1)]);
        station(&mut world, LEA, &[]);
        station(&mut world, TOM, &[(Hull::Interceptor, 40)]);
        assert_eq!(
            points(&world, &settings, NOW, LEA),
            Some(Points {
                total: 6,
                economy: 0,
                military: 6
            })
        );
        assert_eq!(total(&world, &settings, TOM), 40);
        settings.change(Param::ScorePerShip, 5, GameMs(0), true).unwrap();
        assert_eq!(total(&world, &settings, LEA), 30);
    }

    #[test]
    fn the_total_adds_economy_and_military() {
        let settings = flat_price(1000);
        let mut world = seated(&[LEA]);
        own(&mut world, LEA, 1, &[(Facility::Vault, 4)], (0, 0));
        world.research.realms.entry(LEA).or_default().astronomy = 1;
        station(&mut world, LEA, &[(Hull::Hunter, 2)]);
        assert_eq!(
            points(&world, &settings, NOW, LEA),
            Some(Points {
                total: 7,
                economy: 5,
                military: 2
            })
        );
        assert_eq!(world.score(&settings, NOW, LEA), Some(7));
    }

    #[test]
    fn the_score_is_the_same_on_every_call_and_changes_nothing() {
        let (mut world, settings) = bare_round();
        let capital = world.players[&LEA].capital.unwrap();
        let raise = Command::Raise {
            player: LEA,
            world: capital,
            facility: Facility::PsiQuarry,
        };
        world.apply(&settings, NOW, &raise).unwrap();
        station(&mut world, TOM, &[(Hull::Frigate, 4)]);
        let before = world.clone();
        let first: Vec<_> = [LEA, TOM]
            .iter()
            .map(|player| points(&world, &settings, NOW, *player))
            .collect();
        let again: Vec<_> = [LEA, TOM]
            .iter()
            .map(|player| points(&before.clone(), &settings, NOW, *player))
            .collect();
        assert_eq!(first, again);
        assert_eq!(world, before, "scoring changes the world not");
        assert_eq!(first[0].map(|points| points.total), Some(1));
        assert_eq!(first[1].map(|points| points.total), Some(4));
    }

    #[test]
    fn wealth_is_the_building_stock_of_the_own_worlds() {
        let mut world = seated(&[LEA, TOM]);
        own(&mut world, LEA, 1, &[], (100, 20));
        own(&mut world, LEA, 2, &[], (3, 4));
        own(&mut world, TOM, 3, &[], (1_000, 0));
        world
            .universe
            .planets
            .get_mut(&place(1))
            .unwrap()
            .stock
            .insert(Good::Promethium, 9_999);
        assert_eq!(wealth(&world, LEA), 127, "Promethium is no building resource");
        assert_eq!(wealth(&world, TOM), 1_000);
        assert_eq!(wealth(&world, PlayerId(9)), 0);
    }

    #[test]
    fn the_median_wealth_of_an_odd_count_is_the_middle() {
        let settings = Settings::defaults();
        let mut world = seated(&[PlayerId(1), PlayerId(2), PlayerId(3)]);
        own(&mut world, PlayerId(1), 1, &[], (900, 0));
        own(&mut world, PlayerId(2), 2, &[], (10, 0));
        own(&mut world, PlayerId(3), 3, &[], (50, 0));
        assert_eq!(median_wealth(&world, &settings, NOW), 50);
    }

    #[test]
    fn the_median_wealth_of_an_even_count_is_the_upper_middle() {
        let settings = Settings::defaults();
        let mut world = seated(&[PlayerId(1), PlayerId(2), PlayerId(3), PlayerId(4)]);
        own(&mut world, PlayerId(1), 1, &[], (900, 0));
        own(&mut world, PlayerId(2), 2, &[], (10, 0));
        own(&mut world, PlayerId(3), 3, &[], (50, 0));
        own(&mut world, PlayerId(4), 4, &[], (0, 70));
        assert_eq!(median_wealth(&world, &settings, NOW), 70);
    }

    #[test]
    fn the_median_wealth_counts_players_without_worlds() {
        let settings = Settings::defaults();
        let mut world = seated(&[PlayerId(1), PlayerId(2), PlayerId(3)]);
        own(&mut world, PlayerId(1), 1, &[], (900, 0));
        assert_eq!(median_wealth(&world, &settings, NOW), 0);
        let mut free = Planet::unclaimed("Frei".to_owned(), PlanetKind::Normal, 0, 1);
        free.stock.insert(Good::Adamant, 5_000);
        world.universe.planets.insert(place(9), free);
        assert_eq!(median_wealth(&world, &settings, NOW), 0, "a free world is nobody's");
    }

    #[test]
    fn the_median_wealth_of_an_empty_round_is_zero() {
        assert_eq!(median_wealth(&World::default(), &Settings::defaults(), NOW), 0);
        let mut one = seated(&[LEA]);
        own(&mut one, LEA, 1, &[], (12, 30));
        assert_eq!(median_wealth(&one, &Settings::defaults(), NOW), 42);
    }

    #[test]
    fn a_joined_round_has_a_median_wealth() {
        let (world, settings) = bare_round();
        // both realms start with 20000 Adamant and 10000 Psikristall
        assert_eq!(median_wealth(&world, &settings, NOW), 30_000);
    }
}
