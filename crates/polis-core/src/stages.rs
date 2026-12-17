//! The stages of a realm and what they open in the interface
//! (okf/features/v3-first-hours.md section 2, v3-progressive-disclosure.md
//! sections 1 and 3; part 1 of „Einstieg und Tutorial“).
//!
//! A stage is derived from facts of the world (research, size, events), the
//! highest stage whose trigger has fired wins. The focus or career of a
//! player only sorts, it never locks (catalogue L-01). Every threshold is a
//! number of `params.toml`.
//!
//! The derivation itself lives in `research::ages` (the table of the stages);
//! this module adds what the interface needs: the trigger and the reason of a
//! stage, the floor of the round and how a menu entry is shown.

use polis_config::{GameMs, Param, Settings};

use crate::research::{self, Tech};
use crate::world::{PlayerId, World};

/// The stages by their names, as the table of the first hours numbers them.
pub const LANDING: usize = 0;
/// Astronomie opens the coordinates.
pub const COORDINATES: usize = LANDING + 1;
/// The first flight.
pub const FLIGHT: usize = COORDINATES + 1;
/// The first contact: satellites, messages, the guild.
pub const CONTACT: usize = FLIGHT + 1;
/// Several own worlds.
pub const COLONIES: usize = CONTACT + 1;
/// Shield and dock.
pub const SHIELD: usize = COLONIES + 1;
/// The whole galaxy.
pub const GALAXY: usize = SHIELD + 1;
/// Between the galaxies.
pub const BETWEEN: usize = GALAXY + 1;
/// Sectors.
pub const SECTORS: usize = BETWEEN + 1;
/// The monuments.
pub const MONUMENTS: usize = SECTORS + 1;
/// The first signs of the power from outside.
pub const SIGNS: usize = MONUMENTS + 1;

/// The last stage („Der Sturm“); the stages run from 0 to it.
pub const LAST: usize = research::STAGES.len() - 1;

/// What opens a stage (v3-progressive-disclosure.md section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// A research, such as Astronomie 1.
    Research,
    /// The size of the realm, such as a second world.
    Size,
    /// An event of the round, such as the storm.
    Event,
    /// What the player practices (his focus or career): sorts, never locks.
    Practice,
}

/// How a menu entry is shown to a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Its stage is reached: it opens its window.
    Open,
    /// Below its stage, with the option „Alles zeigen“: greyed out, its
    /// tooltip names the reason.
    Locked,
    /// Below its stage: not shown at all.
    Hidden,
}

/// The stage of `player`, derived from the facts of the world: the highest
/// stage whose trigger has fired.
#[must_use]
pub fn stage_of(world: &World, player: PlayerId, settings: &Settings, moment: GameMs) -> usize {
    research::stage(world, player, settings, moment)
}

/// The German name of a stage, as in the table of the first hours.
#[must_use]
pub fn name(stage: usize) -> Option<&'static str> {
    research::STAGES.get(stage).map(|known| known.name)
}

/// What opens `stage`.
#[must_use]
pub fn trigger(stage: usize) -> Trigger {
    match stage {
        COLONIES | SECTORS => Trigger::Size,
        SIGNS | LAST => Trigger::Event,
        _ => Trigger::Research,
    }
}

/// The reason text of `stage` that names its trigger, such as „Öffnet mit
/// Astronomie 1“, with the numbers as they stand at `moment`; empty for the
/// landing, which is open from the start.
#[must_use]
pub fn reason(stage: usize, settings: &Settings, moment: GameMs) -> String {
    let opens = |what: String| format!("Öffnet mit {what}");
    match stage {
        LANDING => String::new(),
        COORDINATES => opens(format!(
            "Astronomie {}",
            settings.value(Param::StageCoordinatesAstronomy, moment)
        )),
        FLIGHT => opens(Tech::Communication1.name().to_owned()),
        CONTACT => opens(format!("{} oder einer Gilde", Tech::Communication3.name())),
        COLONIES => opens(format!(
            "{} eigenen Welten",
            settings.value(Param::StageColoniesWorlds, moment)
        )),
        SHIELD => opens(Tech::ShieldDome.name().to_owned()),
        GALAXY => opens(format!("Astronomie {}", research::astronomy::galaxy_level())),
        BETWEEN => opens(format!("Astronomie {}", research::astronomy::galaxy_level() + 1)),
        SECTORS => opens(format!(
            "{} eigenen Welten",
            settings.value(Param::StageSectorWorlds, moment)
        )),
        MONUMENTS => opens(format!("Astronomie {}", research::deepest())),
        SIGNS => opens("den ersten Zeichen der Astrophagen".to_owned()),
        _ => opens("dem Sturm der Macht von außen".to_owned()),
    }
}

/// The stage shown to a player: the derived one, raised to the stage floor of
/// the round (`stage.floor`), never past [`LAST`].
#[must_use]
pub fn with_floor(derived: usize, floor: i64) -> usize {
    let floor = usize::try_from(floor).unwrap_or(0);
    derived.max(floor).min(LAST)
}

/// How an entry of stage `entry` is shown to a player at stage `reached`,
/// with or without the option „Alles zeigen“.
#[must_use]
pub fn shown(entry: usize, reached: usize, show_all: bool) -> Shown {
    if entry <= reached {
        Shown::Open
    } else if show_all {
        Shown::Locked
    } else {
        Shown::Hidden
    }
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Param, Settings};

    use super::*;
    use crate::Place;
    use crate::gates::Career;
    use crate::guilds::{Doctrine, Order};
    use crate::outside::Storm;
    use crate::research::Tech;
    use crate::world::Command;

    const START: GameMs = GameMs(5);

    /// The numbers of the stage table; each must be a number of
    /// `params.toml`, so the admin can change it (no literal in the rules).
    const COORDINATES: &str = "stage.coordinates_astronomy";
    const COLONIES: &str = "stage.colonies_worlds";
    const FLOOR: &str = "stage.floor";

    fn number(code: &str) -> Param {
        Param::from_code(code).unwrap_or_else(|| panic!("the number {code} is missing in params.toml"))
    }

    fn round() -> (World, Settings, PlayerId) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, START, &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        (world, settings, PlayerId(1))
    }

    fn learn(world: &mut World, player: PlayerId, tech: Tech) {
        world.research.realms.entry(player).or_default().done.insert(tech);
    }

    fn see(world: &mut World, player: PlayerId, level: i64) {
        world.research.realms.entry(player).or_default().astronomy = level;
    }

    fn settle(world: &mut World, player: PlayerId, count: usize) {
        let free: Vec<Place> = world
            .universe
            .planets
            .iter()
            .filter(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .take(count)
            .collect();
        assert_eq!(free.len(), count, "enough free worlds");
        for place in free {
            assert!(world.universe.grant(place, Some(player)));
        }
    }

    fn join_guild(world: &mut World, settings: &Settings, player: PlayerId) {
        let found = Order::Found {
            player,
            name: "Eisgilde".to_owned(),
            sigil: "EIS".to_owned(),
            doctrine: Doctrine::Schwurbund,
        };
        // founding needs Kommunikation 3; the guild alone is what the tests want
        learn(world, player, Tech::Communication3);
        world.apply(settings, START, &Command::Guild(found)).unwrap();
        world
            .research
            .realms
            .entry(player)
            .or_default()
            .done
            .remove(&Tech::Communication3);
        assert!(crate::guilds::guild_of(world, player).is_some());
    }

    #[test]
    fn there_are_twelve_stages_named_as_in_the_table_of_the_first_hours() {
        assert_eq!(LAST, 11);
        let names: Vec<_> = (0..=LAST).map(|stage| name(stage).unwrap()).collect();
        assert_eq!(
            names,
            [
                "Landung",
                "Koordinaten",
                "Erster Flug",
                "Erster Kontakt",
                "Kolonien",
                "Schild und Dock",
                "Galaxie",
                "Zwischen den Galaxien",
                "Sektoren",
                "Monumente",
                "Zeichen",
                "Der Sturm",
            ]
        );
        assert_eq!(name(LAST + 1), None);
    }

    #[test]
    fn the_first_stages_follow_research_guild_and_worlds() {
        let (world, settings, lea) = round();
        let at = |world: &World| stage_of(world, lea, &settings, START);
        assert_eq!(at(&world), 0, "a new realm lands");

        let mut seen = world.clone();
        see(&mut seen, lea, 1);
        assert_eq!(at(&seen), 1, "Astronomie 1 opens the coordinates");

        let mut flown = world.clone();
        learn(&mut flown, lea, Tech::Communication1);
        assert_eq!(at(&flown), 2, "Kommunikation 1 opens the first flight");

        let mut heard = world.clone();
        learn(&mut heard, lea, Tech::Communication3);
        assert_eq!(at(&heard), 3, "Kommunikation 3 opens the first contact");

        let mut member = world.clone();
        join_guild(&mut member, &settings, lea);
        assert_eq!(at(&member), 3, "a guild member has made first contact");

        let mut settled = world.clone();
        settle(&mut settled, lea, 1);
        assert_eq!(at(&settled), 4, "a second own world opens the colonies");
    }

    #[test]
    fn the_highest_trigger_that_fired_wins() {
        let (mut world, settings, lea) = round();
        join_guild(&mut world, &settings, lea);
        see(&mut world, lea, 1);
        assert_eq!(stage_of(&world, lea, &settings, START), 3, "guild over Astronomie 1");
        settle(&mut world, lea, 1);
        assert_eq!(
            stage_of(&world, lea, &settings, START),
            4,
            "a skipped line does not lock"
        );
    }

    #[test]
    fn the_later_stages_follow_the_facts_of_research_size_and_events() {
        let (mut world, settings, lea) = round();
        learn(&mut world, lea, Tech::ShieldDome);
        assert_eq!(stage_of(&world, lea, &settings, START), 5);
        world.storm = Some(Storm {
            appeared: START,
            fallen: 0,
        });
        assert_eq!(
            stage_of(&world, lea, &settings, START),
            LAST,
            "the storm opens the last stage"
        );
    }

    #[test]
    fn every_threshold_of_the_first_stages_is_a_number_of_the_admin() {
        let coordinates = number(COORDINATES).spec();
        assert_eq!(coordinates.default, 1, "Astronomie 1");
        assert!(coordinates.live);
        let colonies = number(COLONIES).spec();
        assert_eq!(colonies.default, 2, "two own worlds");
        assert!(colonies.live);
        let floor = number(FLOOR).spec();
        assert_eq!(floor.default, 0, "a real round starts at the landing");
        assert_eq!((floor.lowest, floor.highest), (0, i64::try_from(LAST).unwrap()));
        assert!(floor.live, "the admin jumps during a running round");
    }

    #[test]
    fn the_coordinates_follow_their_number_not_a_literal() {
        let (mut world, mut settings, lea) = round();
        settings.change(number(COORDINATES), 2, GameMs(0), false).unwrap();
        see(&mut world, lea, 1);
        assert_eq!(
            stage_of(&world, lea, &settings, START),
            0,
            "Astronomie 1 is no longer enough"
        );
        see(&mut world, lea, 2);
        assert_eq!(stage_of(&world, lea, &settings, START), 1);
        assert_eq!(reason(1, &settings, START), "Öffnet mit Astronomie 2");
    }

    #[test]
    fn the_colonies_follow_their_number_not_a_literal() {
        let (mut world, mut settings, lea) = round();
        settings.change(number(COLONIES), 3, GameMs(0), false).unwrap();
        settle(&mut world, lea, 1);
        assert_eq!(
            stage_of(&world, lea, &settings, START),
            0,
            "two worlds are no longer enough"
        );
        settle(&mut world, lea, 1);
        assert_eq!(stage_of(&world, lea, &settings, START), 4);
        assert_eq!(reason(4, &settings, START), "Öffnet mit 3 eigenen Welten");
    }

    #[test]
    fn the_focus_sorts_and_never_locks() {
        for stage in 0..=LAST {
            assert_ne!(
                trigger(stage),
                Trigger::Practice,
                "stage {stage} must open by research, size or an event (L-01)"
            );
        }
        let (mut world, settings, lea) = round();
        see(&mut world, lea, 1);
        let before = stage_of(&world, lea, &settings, START);
        world.gates.careers.insert(lea, Career { deeds: 0, last: START });
        assert_eq!(
            stage_of(&world, lea, &settings, START),
            before,
            "a career changes no stage"
        );
        assert_eq!(trigger(1), Trigger::Research);
        assert_eq!(trigger(4), Trigger::Size);
        assert_eq!(trigger(LAST), Trigger::Event);
    }

    #[test]
    fn every_stage_names_what_opens_it() {
        let settings = Settings::defaults();
        assert_eq!(reason(1, &settings, START), "Öffnet mit Astronomie 1");
        assert_eq!(
            reason(2, &settings, START),
            format!("Öffnet mit {}", Tech::Communication1.name())
        );
        assert!(reason(3, &settings, START).contains(Tech::Communication3.name()));
        assert_eq!(reason(4, &settings, START), "Öffnet mit 2 eigenen Welten");
        for stage in 1..=LAST {
            assert!(
                reason(stage, &settings, START).starts_with("Öffnet mit "),
                "stage {stage}: {:?}",
                reason(stage, &settings, START)
            );
        }
        assert_eq!(reason(0, &settings, START), "", "the landing is open from the start");
    }

    #[test]
    fn the_floor_of_the_round_raises_the_stage_and_never_lowers_it() {
        assert_eq!(with_floor(0, 0), 0);
        assert_eq!(with_floor(0, 4), 4, "the admin jumps to the colonies");
        assert_eq!(with_floor(5, 2), 5, "a floor never lowers");
        assert_eq!(with_floor(0, 11), LAST, "the old scenarios see everything");
        assert_eq!(with_floor(0, 99), LAST);
    }

    #[test]
    fn below_its_stage_an_entry_is_hidden_or_greyed_with_alles_zeigen() {
        assert_eq!(shown(0, 0, false), Shown::Open);
        assert_eq!(shown(4, 4, false), Shown::Open);
        assert_eq!(shown(1, 4, false), Shown::Open);
        assert_eq!(shown(4, 0, false), Shown::Hidden);
        assert_eq!(shown(4, 0, true), Shown::Locked);
        assert_eq!(shown(4, 3, true), Shown::Locked);
    }

    #[test]
    fn every_stage_name_is_the_place_of_its_constant() {
        for (stage, expected) in [
            (LANDING, "Landung"),
            (super::COORDINATES, "Koordinaten"),
            (FLIGHT, "Erster Flug"),
            (CONTACT, "Erster Kontakt"),
            (super::COLONIES, "Kolonien"),
            (SHIELD, "Schild und Dock"),
            (GALAXY, "Galaxie"),
            (BETWEEN, "Zwischen den Galaxien"),
            (SECTORS, "Sektoren"),
            (MONUMENTS, "Monumente"),
            (SIGNS, "Zeichen"),
            (LAST, "Der Sturm"),
        ] {
            assert_eq!(name(stage), Some(expected));
        }
    }

    #[test]
    fn the_later_reasons_name_their_research_size_or_event() {
        let settings = Settings::defaults();
        let galaxy = research::astronomy::galaxy_level();
        let sectors = settings.value(Param::StageSectorWorlds, START);
        assert_eq!(
            reason(SHIELD, &settings, START),
            format!("Öffnet mit {}", Tech::ShieldDome.name())
        );
        assert_eq!(
            reason(GALAXY, &settings, START),
            format!("Öffnet mit Astronomie {galaxy}")
        );
        assert_eq!(
            reason(BETWEEN, &settings, START),
            format!("Öffnet mit Astronomie {}", galaxy + 1)
        );
        assert_eq!(
            reason(SECTORS, &settings, START),
            format!("Öffnet mit {sectors} eigenen Welten")
        );
        assert_eq!(
            reason(MONUMENTS, &settings, START),
            format!("Öffnet mit Astronomie {}", research::deepest())
        );
        assert_eq!(
            reason(SIGNS, &settings, START),
            "Öffnet mit den ersten Zeichen der Astrophagen"
        );
        assert_eq!(
            reason(LAST, &settings, START),
            "Öffnet mit dem Sturm der Macht von außen"
        );
    }

    #[test]
    fn a_guild_alone_does_not_end_the_guide_of_the_first_hours() {
        let (mut world, settings, lea) = round();
        join_guild(&mut world, &settings, lea);
        assert_eq!(stage_of(&world, lea, &settings, START), CONTACT);
        assert!(
            research::guide(&world, lea, &settings, START).is_some(),
            "the drill is still to build"
        );
        learn(&mut world, lea, Tech::Communication3);
        assert!(research::guide(&world, lea, &settings, START).is_none());
    }
}
