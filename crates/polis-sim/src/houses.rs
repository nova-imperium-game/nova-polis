//! The bots of the houses, the succession and influence (B5): what a bot does
//! when its strategy picks one of these systems.

use polis_config::{GameMs, Settings};
use polis_core::houses::{Candidate, Deal, HouseCommand, Reunion};
use polis_core::influence::{self, BeaconKind, InfluenceCommand, Level};
use polis_core::rng::Rng;
use polis_core::{Command, PlayerId, System, World};

fn one_of<T: Copy>(random: &mut Rng, choices: &[T]) -> Option<T> {
    // below(0) is 0, and an empty list has nothing there
    let count = u64::try_from(choices.len()).ok()?;
    choices.get(usize::try_from(random.below(count)).ok()?).copied()
}

/// The command of a bot in `system`, if it is one of these systems and the
/// bot finds something to do.
#[must_use]
pub fn decide(
    system: System,
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<Command> {
    match system {
        System::Relations => relations(world, player, random).map(Command::Houses),
        System::Succession => succession(world, player, random).map(Command::Houses),
        System::Influence => influence_step(world, settings, moment, player, random).map(Command::Influence),
        _ => None,
    }
}

fn relations(world: &World, player: PlayerId, random: &mut Rng) -> Option<HouseCommand> {
    let realm = world.houses.realms.get(&player)?;
    if let Some((house, _)) = realm.houses.iter().find(|(_, relation)| relation.plea.is_some()) {
        let agree = random.below(1 + 1) == 0;
        return Some(HouseCommand::Answer {
            player,
            house: *house,
            agree,
        });
    }
    let houses: Vec<_> = realm.houses.keys().copied().collect();
    let house = one_of(random, &houses)?;
    let deal: Deal = one_of(random, Deal::open_to(&realm.houses[&house]))?;
    Some(HouseCommand::Deal { player, house, deal })
}

fn succession(world: &World, player: PlayerId, random: &mut Rng) -> Option<HouseCommand> {
    let realm = world.houses.realms.get(&player)?;
    if !realm.seceded.is_empty() {
        let reunion = one_of(random, Reunion::ALL)?;
        return Some(HouseCommand::Reunite { player, reunion });
    }
    if realm.heir.is_some() {
        return None;
    }
    let candidate = one_of(random, Candidate::ALL)?;
    Some(HouseCommand::NameHeir { player, candidate })
}

fn influence_step(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<InfluenceCommand> {
    if let Some(corridor) = world
        .influence
        .corridors
        .iter()
        .position(|corridor| corridor.owner == player && corridor.plundered && !corridor.escorted)
    {
        return Some(InfluenceCommand::Escort { player, corridor });
    }
    let reached: Vec<_> = influence::reach(world, settings, moment, player).into_keys().collect();
    let beacon_spot: Vec<_> = reached
        .iter()
        .copied()
        .filter(|system| {
            !world.influence.beacons.contains_key(system)
                && influence::standing(world, settings, moment, player, *system).level >= Level::Say
        })
        .collect();
    if random.below(1 + 1 + 1) == 0
        && let Some(system) = one_of(random, &beacon_spot)
    {
        let kind = one_of(random, BeaconKind::ALL)?;
        return Some(InfluenceCommand::BuildBeacon { player, system, kind });
    }
    let from = one_of(random, &reached)?;
    let known: Vec<_> = world
        .universe
        .knowledge
        .get(&player)?
        .iter()
        .copied()
        .filter(|system| system.galaxy == from.galaxy && !reached.contains(system))
        .collect();
    let until = one_of(random, &known)?;
    Some(InfluenceCommand::OpenCorridor { player, from, until })
}

#[cfg(test)]
mod tests {
    use super::*;
    use polis_core::GameMs as Moment;
    use polis_core::houses::{HouseId, Plea, Relation, Stance};
    use polis_core::influence::{Beacon, Corridor, Lane};
    use polis_core::universe::SystemRef;

    fn founded() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Bot".to_owned() })
            .unwrap();
        (world.as_of(&settings, GameMs(0)), settings)
    }

    fn relation(stance: Stance, plea: bool) -> Relation {
        Relation {
            appeared: Moment(0),
            greeted: true,
            stance,
            standing: 30,
            claim: None,
            plea: plea.then_some(Plea {
                asked: Moment(0),
                deadline: Moment(1),
                stance,
            }),
            last_plea: Moment(0),
            last_tribute: Moment(0),
            council_seat: false,
            levied: false,
        }
    }

    fn many(world: &World, settings: &Settings, system: System) -> Vec<Command> {
        (0..300)
            .filter_map(|seed| decide(system, world, settings, GameMs(0), PlayerId(1), &mut Rng::new(seed)))
            .collect()
    }

    #[test]
    fn a_bot_answers_pleas_both_ways_and_deals_what_is_open() {
        let (mut world, settings) = founded();
        assert!(many(&world, &settings, System::Relations).is_empty(), "nobody met yet");
        let realm = world.houses.realms.get_mut(&PlayerId(1)).unwrap();
        realm.houses.insert(HouseId::Thal, relation(Stance::Neutral, false));
        realm.houses.insert(HouseId::Askar, relation(Stance::Vassal, true));
        let answers = many(&world, &settings, System::Relations);
        let agreed: Vec<bool> = answers
            .iter()
            .map(|command| match command {
                Command::Houses(HouseCommand::Answer {
                    house: HouseId::Askar,
                    agree,
                    ..
                }) => *agree,
                other => panic!("only the plea is answered: {other:?}"),
            })
            .collect();
        let yes = agreed.iter().filter(|agree| **agree).count();
        assert_eq!((yes, agreed.len()), (144, 300), "both answers, as the seeds fall");
        let realm = world.houses.realms.get_mut(&PlayerId(1)).unwrap();
        realm.houses.get_mut(&HouseId::Askar).unwrap().plea = None;
        realm.houses.insert(HouseId::Veyr, relation(Stance::Ally, false));
        let realm = &world.houses.realms[&PlayerId(1)];
        let deals = many(&world, &settings, System::Relations);
        for command in &deals {
            let Command::Houses(HouseCommand::Deal { house, deal, .. }) = command else {
                panic!("a deal: {command:?}")
            };
            assert!(Deal::open_to(&realm.houses[house]).contains(deal), "{house:?} {deal:?}");
        }
        assert!(deals.len() < 300, "an ally has nothing open");
        let houses: std::collections::BTreeSet<_> = deals
            .iter()
            .filter_map(|command| match command {
                Command::Houses(HouseCommand::Deal { house, .. }) => Some(*house),
                _ => None,
            })
            .collect();
        assert_eq!(houses.len(), 2, "{houses:?}");
    }

    #[test]
    fn a_bot_reunites_a_split_realm_and_names_one_heir() {
        let (mut world, settings) = founded();
        let names = many(&world, &settings, System::Succession);
        assert!(
            names
                .iter()
                .all(|command| matches!(command, Command::Houses(HouseCommand::NameHeir { .. })))
        );
        assert_eq!(names.len(), 300);
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let realm = world.houses.realms.get_mut(&PlayerId(1)).unwrap();
        realm.heir = Some(Candidate::Daughter);
        assert!(
            many(&world, &settings, System::Succession).is_empty(),
            "the heir is named"
        );
        world
            .houses
            .realms
            .get_mut(&PlayerId(1))
            .unwrap()
            .seceded
            .insert(capital, None);
        let back = many(&world, &settings, System::Succession);
        assert_eq!(back.len(), 300);
        assert!(
            back.iter()
                .all(|command| matches!(command, Command::Houses(HouseCommand::Reunite { .. })))
        );
    }

    #[test]
    fn a_bot_guards_its_plundered_corridor_builds_beacons_and_opens_corridors_nearby() {
        let (mut world, settings) = founded();
        let home = world.players[&PlayerId(1)].capital.unwrap().system_ref();
        let near = *world
            .universe
            .systems
            .keys()
            .find(|system| system.galaxy == home.galaxy && **system != home)
            .unwrap();
        let corridor = |owner: u32, plundered: bool, escorted: bool| Corridor {
            owner: PlayerId(owner),
            from: home,
            until: near,
            lane: Lane::Warp,
            name: "Route".to_owned(),
            plundered,
            escorted,
            torn: false,
        };
        world.influence.corridors = vec![
            corridor(2, true, false),
            corridor(1, true, true),
            corridor(1, true, false),
        ];
        for command in many(&world, &settings, System::Influence) {
            assert!(
                matches!(
                    command,
                    Command::Influence(InfluenceCommand::Escort { corridor: 2, .. })
                ),
                "{command:?}"
            );
        }
        world.influence.corridors.pop();
        let known = world.universe.knowledge.entry(PlayerId(1)).or_default();
        known.clear();
        let far = SystemRef {
            galaxy: home.galaxy + 1,
            system: 1,
        };
        known.insert(far);
        known.insert(home);
        known.insert(near);
        let lonely = SystemRef {
            galaxy: home.galaxy,
            system: home.system.max(near.system) + 1,
        };
        known.insert(lonely);
        world.influence.beacons.insert(
            home,
            Beacon {
                owner: PlayerId(1),
                kind: BeaconKind::Relay,
            },
        );
        let steps = many(&world, &settings, System::Influence);
        let reached = influence::reach(&world, &settings, GameMs(0), PlayerId(1));
        let mut beacons = 0;
        let mut opened = 0;
        for command in &steps {
            match command {
                Command::Influence(InfluenceCommand::BuildBeacon { system, .. }) => {
                    beacons += 1;
                    assert_eq!(*system, near, "a say and no beacon yet");
                }
                Command::Influence(InfluenceCommand::OpenCorridor { from, until, .. }) => {
                    opened += 1;
                    assert!(reached.contains_key(from));
                    assert_eq!(*until, lonely, "known, in the galaxy, not reached yet");
                }
                other => panic!("{other:?}"),
            }
        }
        assert!(
            beacons > 0 && beacons * 3 < opened * 2,
            "{beacons} beacons, {opened} corridors"
        );
    }

    #[test]
    fn a_bot_names_an_heir_and_opens_corridors() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Bot".to_owned() })
            .unwrap();
        let mut random = Rng::new(7);
        let named = decide(
            System::Succession,
            &world,
            &settings,
            GameMs(0),
            PlayerId(1),
            &mut random,
        );
        assert!(named.is_none(), "no realm before the first command settles it");
        let world = world.as_of(&settings, GameMs(0));
        let named = decide(
            System::Succession,
            &world,
            &settings,
            GameMs(0),
            PlayerId(1),
            &mut random,
        );
        assert!(matches!(named, Some(Command::Houses(HouseCommand::NameHeir { .. }))));
        let opened = decide(
            System::Influence,
            &world,
            &settings,
            GameMs(0),
            PlayerId(1),
            &mut random,
        );
        assert!(matches!(opened, Some(Command::Influence(_))), "{opened:?}");
        assert!(decide(System::Trade, &world, &settings, GameMs(0), PlayerId(1), &mut random).is_none());
    }
}
