//! Monuments in the window `auswahl` of the map (§12,
//! okf/features/monuments.md): who built the swarm, that no second one can
//! stand at the star, where its energy goes and to whom it is released.

use polis_core::chart::{ChartObject, Kind};
use polis_core::monuments::{self, Yield};
use polis_core::research::Order;
use polis_core::research::sky::{Bonds, Group, Swarm};
use polis_core::universe::SystemRef;
use polis_core::{Command, Param, PlayerId};
use serde_json::{Value, json};

use super::research::percent;
use super::universe::grouped;
use super::{Action, Viewer, WindowSystem};
use crate::game::Round;
use crate::game::map::SELECTION;
use crate::game::notices::{largest_unit, left_label};

/// Buy a share of the swarm (`data-a` = its system `g:s`).
pub const BUY: &str = "anteil";

/// Claim the asteroid belt of a system (`data-a` = the system `g:s`; belts
/// part 2, §12, E/v3-politics/6).
pub const CLAIM: &str = "guertel";

/// The actions of monuments in the window `auswahl`; the map draws it.
pub const WINDOWS: WindowSystem = WindowSystem {
    keys: &[SELECTION],
    view: no_view,
    action,
};

fn no_view(_viewer: Viewer<'_>, _window: &str, _argument: Option<&str>) -> Option<serde_json::Value> {
    None
}

/// The command of buying a share.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    if action.name != BUY && action.name != CLAIM {
        return None;
    }
    let seat = viewer.seat;
    let claiming = action.name == CLAIM;
    Some(
        action
            .argument
            .parse::<SystemRef>()
            .map(|system| {
                if claiming {
                    Command::ClaimBelt { player: seat, system }
                } else {
                    Command::Research(Order::Buy { player: seat, system })
                }
            })
            .map_err(|_| format!("Unbekanntes System: {}", action.argument)),
    )
}

/// What the window `auswahl` says about an asteroid belt (mark
/// `polis_core::monuments::BELT_ART`): „Asteroidengürtel“, „Frei“ or
/// „Vergeben an <Reich>“, and the button „Gürtel beanspruchen“ (`guertel`),
/// enabled only for a realm with a world and a Bergungsschiff in the system
/// while the belt is free and the belts are open (`sky.belt_open_ms`).
#[must_use]
pub fn belt_selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    if object.kind != Kind::Mark(monuments::BELT_ART.to_owned()) {
        return None;
    }
    let round = viewer.round;
    let world = round.world_now();
    let system: SystemRef = object.path.parse().ok()?;
    let holder = world.universe.belt_claims.get(&system).copied();
    let status = holder.map_or_else(
        || "Frei".to_owned(),
        |player| format!("Vergeben an {}", round.name_of(player)),
    );
    let settled = world
        .universe
        .worlds_of(viewer.seat)
        .any(|(place, _)| place.system_ref() == system && !world.houses.is_lost(Some(viewer.seat), *place));
    let moment = round.game_time();
    let open = moment.0 >= round.settings.value(Param::SkyBeltOpenMs, moment);
    let ready = open && holder.is_none() && settled && world.navy.salvage_in(viewer.seat, system);
    let lines = vec![
        status,
        "Ein Bergungsschiff holt hier Adamant; ein Gürtel gehört nur einem Reich.".to_owned(),
    ];
    Some(json!({
        "title": "Asteroidengürtel",
        "lines": lines,
        "actions": [{ "n": CLAIM, "a": system.to_string(), "label": "Gürtel beanspruchen", "enabled": ready }],
    }))
}

/// What a realm with a world in the system reads about buying a share,
/// and the button.
fn sale(round: &Round, seat: PlayerId, system: SystemRef, swarm: &Swarm) -> (Vec<String>, Vec<Value>) {
    let world = &round.world;
    let moment = round.game_time();
    let settled = world
        .universe
        .worlds_of(seat)
        .any(|(place, _)| place.system_ref() == system);
    if swarm.owner == seat || !settled {
        return (Vec::new(), Vec::new());
    }
    let running = Bonds::within(world, moment).bought(system, seat);
    let mut lines: Vec<String> = running
        .map(|until| format!("Dein Anteil läuft {}.", left_label(until.0 - moment.0)))
        .into_iter()
        .collect();
    if !swarm.shares(Group::Sale) {
        return (lines, Vec::new());
    }
    lines.push(format!(
        "Anteil: {} Adamant für {} Energie für deine Welten hier.",
        grouped(swarm.share_price(&round.settings, moment).adamant),
        largest_unit(round.settings.value(Param::DysonShareMs, moment))
    ));
    let label = if running.is_some() {
        "Anteil verlängern"
    } else {
        "Anteil kaufen"
    };
    (
        lines,
        vec![json!({ "n": BUY, "a": system.to_string(), "label": label })],
    )
}

/// The window where the owner raises the swarm and releases its energy.
const ASTRONOMY: &str = "astro";

/// What the window `auswahl` says about a monument.
#[must_use]
pub fn selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    if object.kind != Kind::Mark(monuments::ART.to_owned()) {
        return None;
    }
    let round = viewer.round;
    let world = &round.world;
    let (system, swarm) = world
        .research
        .swarms
        .iter()
        .find(|(system, _)| system.to_string() == object.path)?;
    if !monuments::sees(world, viewer.seat, *system) {
        return None;
    }
    let mine = swarm.owner == viewer.seat;
    let builder = if mine {
        format!("Dein Monument, Stufe {}.", swarm.level)
    } else {
        format!("Gebaut von {}, Stufe {}.", round.name_of(swarm.owner), swarm.level)
    };
    let mut lines = vec![builder, "Um diese Sonne kann kein zweites Monument stehen.".to_owned()];
    lines.extend(
        monuments::yields(world, &round.settings, round.game_time(), *system)
            .iter()
            .map(|given| yield_line(round, given)),
    );
    lines.push(released(swarm));
    let (offer, buttons) = sale(round, viewer.seat, *system, swarm);
    lines.extend(offer);
    let actions: Vec<Value> = if mine {
        vec![json!({ "n": "open", "a": ASTRONOMY, "label": "Freigabe ändern" })]
    } else {
        buttons
    };
    Some(json!({
        "title": "Dyson-Schwarm",
        "lines": lines,
        "actions": actions,
    }))
}

fn yield_line(round: &Round, given: &Yield) -> String {
    let name = round
        .world
        .universe
        .planets
        .get(&given.place)
        .map_or_else(|| given.place.to_string(), |planet| planet.name.clone());
    let owner = round.name_of(given.owner);
    if given.permille < 0 {
        format!(
            "{name} ({owner}): im Schatten, −{} % Solarenergie",
            percent(-given.permille)
        )
    } else {
        format!("{name} ({owner}): +{} % Energie", percent(given.permille))
    }
}

fn released(swarm: &Swarm) -> String {
    let groups: Vec<&str> = [
        (Group::Guild, "der Gilde"),
        (Group::Friends, "den Freunden"),
        (Group::Sale, "den Käufern von Anteilen"),
    ]
    .into_iter()
    .filter(|(group, _)| swarm.shares(*group))
    .map(|(_, label)| label)
    .collect();
    if groups.is_empty() {
        "Die Energie bekommen nur die eigenen Welten.".to_owned()
    } else {
        format!("Freigegeben auch {}.", groups.join(" und "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use polis_core::universe::{Place, PlanetKind};
    use polis_core::{Command, GameMs, Planet, PlayerId};

    fn round_with_swarm() -> (Round, Place) {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Mira"] {
            round
                .world
                .apply(&round.settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let capital = round.world.players[&PlayerId(1)].capital.unwrap();
        let neighbour = Place {
            position: 98,
            ..capital
        };
        round.world.universe.planets.insert(
            neighbour,
            Planet::unclaimed("Brandstatt".to_owned(), PlanetKind::Normal, 0, 0),
        );
        round.world.universe.grant(neighbour, Some(PlayerId(2)));
        let mut swarm = Swarm::new(PlayerId(1));
        swarm.level = 2;
        swarm.guild = true;
        round.world.research.swarms.insert(capital.system_ref(), swarm);
        (round, capital)
    }

    fn part(round: &Round, seat: u32) -> Option<String> {
        let chart = crate::game::map::chart_of(round, Some(PlayerId(seat)));
        let mark = chart
            .objects
            .iter()
            .find(|object| object.kind == Kind::Mark(monuments::ART.to_owned()))?;
        selection(
            Viewer {
                round,
                seat: PlayerId(seat),
            },
            mark,
        )
        .map(|part| part.to_string())
    }

    #[test]
    fn the_owner_sees_where_the_energy_goes() {
        let (round, _) = round_with_swarm();
        let part = part(&round, 1).unwrap();
        for wanted in [
            "Dyson-Schwarm",
            "Dein Monument, Stufe 2.",
            "kein zweites Monument",
            "(Lea): +",
            "Brandstatt (Mira): im Schatten, −",
            "Freigegeben auch der Gilde.",
            "Freigabe ändern",
        ] {
            assert!(part.contains(wanted), "{wanted} in {part}");
        }
    }

    #[test]
    fn a_neighbour_who_knows_the_system_sees_the_builder_and_no_switch() {
        let (mut round, capital) = round_with_swarm();
        let system = capital.system_ref();
        round
            .world
            .universe
            .knowledge
            .entry(PlayerId(2))
            .or_default()
            .insert(system);
        let part = part(&round, 2).unwrap();
        assert!(part.contains("Gebaut von Lea, Stufe 2."), "{part}");
        assert!(!part.contains("Freigabe ändern"), "{part}");
        round
            .world
            .universe
            .knowledge
            .entry(PlayerId(2))
            .or_default()
            .remove(&system);
        assert_eq!(super::tests::part(&round, 2), None, "not without knowing the system");
    }

    #[test]
    fn other_targets_and_unshared_swarms() {
        let (mut round, capital) = round_with_swarm();
        let chart = crate::game::map::chart_of(&round, Some(PlayerId(1)));
        let star = chart.objects.iter().find(|object| object.kind == Kind::System).unwrap();
        assert_eq!(
            selection(
                Viewer {
                    round: &round,
                    seat: PlayerId(1)
                },
                star
            ),
            None
        );
        let swarm = round.world.research.swarms.get_mut(&capital.system_ref()).unwrap();
        swarm.guild = false;
        assert!(part(&round, 1).unwrap().contains("nur die eigenen Welten"));
        let swarm = round.world.research.swarms.get_mut(&capital.system_ref()).unwrap();
        swarm.friends = true;
        swarm.guild = true;
        assert!(part(&round, 1).unwrap().contains("der Gilde und den Freunden"));
    }

    #[test]
    fn a_neighbour_buys_a_share_on_the_card() {
        let (mut round, capital) = round_with_swarm();
        let system = capital.system_ref();
        round
            .world
            .universe
            .knowledge
            .entry(PlayerId(2))
            .or_default()
            .insert(system);
        let neighbour = |round: &Round| part(round, 2).unwrap();
        assert!(!neighbour(&round).contains("Anteil"), "not for sale");
        round.world.research.swarms.get_mut(&system).unwrap().sale = true;
        let offered = neighbour(&round);
        let price = round.settings.value(Param::DysonShareAdamant, GameMs(0)) * 2;
        for wanted in [
            format!("Anteil: {} Adamant für ", grouped(price)),
            "Anteil kaufen".to_owned(),
            format!("\"a\":\"{system}\""),
        ] {
            assert!(offered.contains(&wanted), "{wanted} in {offered}");
        }
        assert!(part(&round, 1).unwrap().contains("den Käufern von Anteilen"));
        assert!(!part(&round, 1).unwrap().contains("Anteil kaufen"), "not the owner");
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(2),
        };
        let bought = Action {
            window: SELECTION,
            name: BUY,
            argument: &system.to_string(),
        };
        let command = action(viewer, bought).unwrap().unwrap();
        assert_eq!(
            command,
            Command::Research(Order::Buy {
                player: PlayerId(2),
                system
            })
        );
        let other = Action { name: "open", ..bought };
        assert!(action(viewer, other).is_none());
        let wrong = Action {
            argument: "x",
            ..bought
        };
        assert!(action(viewer, wrong).unwrap().is_err());
        assert_eq!(no_view(viewer, SELECTION, None), None);
        let capital_of_mira = round.world.players[&PlayerId(2)].capital.unwrap();
        round
            .world
            .universe
            .planets
            .get_mut(&capital_of_mira)
            .unwrap()
            .stock
            .insert(polis_core::Good::Adamant, price);
        let settings = round.settings.clone();
        round.world.apply(&settings, GameMs(0), &command).unwrap();
        let running = neighbour(&round);
        assert!(
            running.contains("Dein Anteil läuft noch") && running.contains("Anteil verlängern"),
            "{running}"
        );
        assert!(running.contains("Brandstatt (Mira): +"), "{running}");
        round.world.research.swarms.get_mut(&system).unwrap().sale = false;
        let closed = neighbour(&round);
        assert!(
            closed.contains("Dein Anteil läuft noch") && !closed.contains("verlängern"),
            "{closed}"
        );
        round.world.research.swarms.get_mut(&system).unwrap().sale = true;
        let brandstatt = Place {
            position: 98,
            ..capital
        };
        round.world.universe.grant(brandstatt, None);
        assert!(!neighbour(&round).contains("Anteil:"), "no world there, nothing to buy");
    }

    #[test]
    fn no_change_in_light_reads_as_no_shadow() {
        let (round, capital) = round_with_swarm();
        let given = Yield {
            place: capital,
            owner: PlayerId(1),
            permille: 0,
        };
        assert!(yield_line(&round, &given).ends_with("(Lea): +0 % Energie"));
    }

    // Belts part 2 (red until built): the belt in the window `auswahl`.

    use polis_core::fleets::battle::Focus;
    use polis_core::fleets::design::Hull;
    use polis_core::fleets::{Fleet, Model, Stance, Task};
    use polis_core::universe::{StarKind, SystemSky};

    /// Lea and Mira; an open asteroid belt at Lea's capital, a Bergungsschiff
    /// of Lea there, Mira knows the system but holds no world in it.
    fn round_with_belt() -> (Round, Place) {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .settings
            .change(Param::SkyBeltOpenMs, 0, GameMs(0), false)
            .unwrap();
        for name in ["Lea", "Mira"] {
            round
                .world
                .apply(&round.settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let capital = round.world.players[&PlayerId(1)].capital.unwrap();
        let system = capital.system_ref();
        for entry in round.world.universe.sky.values_mut() {
            entry.belt = false;
        }
        round.world.universe.sky.insert(
            system,
            SystemSky {
                kind: StarKind::YellowDwarf,
                belt: true,
            },
        );
        round.world.universe.reveal(PlayerId(2), system);
        round.world.navy.add_fleet(Fleet {
            owner: PlayerId(1),
            name: "Bergung".to_owned(),
            home: capital,
            place: capital,
            ships: std::collections::BTreeMap::from([(Model::Standard(Hull::Salvage), 1)]),
            stance: Stance::Hold,
            focus: Focus::Small,
            commander: None,
            task: Task::Idle,
        });
        (round, capital)
    }

    fn belt_part(round: &Round, seat: u32) -> Option<Value> {
        let chart = crate::game::map::chart_of(round, Some(PlayerId(seat)));
        let mark = chart
            .objects
            .iter()
            .find(|object| object.kind == Kind::Mark(monuments::BELT_ART.to_owned()))?;
        belt_selection(
            Viewer {
                round,
                seat: PlayerId(seat),
            },
            mark,
        )
    }

    /// The button „Gürtel beanspruchen“: its argument and whether it is on.
    fn claim_button(part: &Value) -> Option<(String, bool)> {
        part["actions"].as_array()?.iter().find_map(|action| {
            (action["n"] == CLAIM && action["label"] == "Gürtel beanspruchen").then(|| {
                (
                    action["a"].as_str().unwrap_or_default().to_owned(),
                    action["enabled"].as_bool().unwrap_or(false),
                )
            })
        })
    }

    #[test]
    fn a_free_belt_offers_the_claim_to_a_realm_with_a_salvage_ship_there() {
        let (round, capital) = round_with_belt();
        let part = belt_part(&round, 1).expect("Lea sees the belt of her system");
        let text = part.to_string();
        assert!(text.contains("Asteroidengürtel"), "{text}");
        assert!(text.contains("Frei"), "{text}");
        assert!(!text.contains("Vergeben an"), "{text}");
        assert_eq!(claim_button(&part), Some((capital.system_ref().to_string(), true)));
    }

    #[test]
    fn without_a_salvage_ship_or_an_own_world_the_button_is_off() {
        let (mut round, capital) = round_with_belt();
        let mira = belt_part(&round, 2).expect("Mira knows the system");
        assert!(mira.to_string().contains("Frei"), "{mira}");
        assert_eq!(
            claim_button(&mira),
            Some((capital.system_ref().to_string(), false)),
            "no world of Mira there"
        );
        round.world.navy.fleets.clear();
        let lea = belt_part(&round, 1).unwrap();
        assert_eq!(
            claim_button(&lea),
            Some((capital.system_ref().to_string(), false)),
            "no Bergungsschiff of Lea there"
        );
    }

    #[test]
    fn before_the_belts_open_the_button_is_off() {
        let (mut round, capital) = round_with_belt();
        round
            .settings
            .change(Param::SkyBeltOpenMs, 1, GameMs(0), false)
            .unwrap();
        let lea = belt_part(&round, 1).unwrap();
        assert_eq!(claim_button(&lea), Some((capital.system_ref().to_string(), false)));
        round.clock.frozen = Some(GameMs(1));
        let lea = belt_part(&round, 1).unwrap();
        assert_eq!(claim_button(&lea), Some((capital.system_ref().to_string(), true)));
    }

    #[test]
    fn a_claimed_belt_names_its_holder_and_offers_nothing() {
        let (mut round, capital) = round_with_belt();
        let system = capital.system_ref();
        let command = action(
            Viewer {
                round: &round,
                seat: PlayerId(1),
            },
            Action {
                window: SELECTION,
                name: CLAIM,
                argument: &system.to_string(),
            },
        )
        .expect("the belt answers its button")
        .unwrap();
        let settings = round.settings.clone();
        round.world.apply(&settings, GameMs(0), &command).unwrap();
        for seat in [1, 2] {
            let part = belt_part(&round, seat).unwrap();
            let text = part.to_string();
            assert!(text.contains("Asteroidengürtel"), "{text}");
            assert!(text.contains("Vergeben an Lea"), "{text}");
            assert!(!text.contains("Frei"), "{text}");
            assert_eq!(claim_button(&part), Some((system.to_string(), false)), "seat {seat}");
        }
    }

    #[test]
    fn the_button_is_the_command_to_claim() {
        let (round, capital) = round_with_belt();
        let system = capital.system_ref();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let pressed = Action {
            window: SELECTION,
            name: CLAIM,
            argument: &system.to_string(),
        };
        assert_eq!(
            crate::game::windows::perform(viewer, pressed),
            Some(Ok(Command::ClaimBelt {
                player: PlayerId(1),
                system
            })),
            "through the register of the windows"
        );
        let wrong = Action {
            argument: "x",
            ..pressed
        };
        assert!(action(viewer, wrong).unwrap().is_err());
        let shown = crate::game::windows::view(viewer, SELECTION, Some(&format!("{}:{system}", monuments::BELT_ART)))
            .expect("the map knows the target");
        assert!(shown.to_string().contains("Gürtel beanspruchen"), "{shown}");
    }
}
