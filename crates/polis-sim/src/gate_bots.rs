//! The bots of the jump gates and of Ordal: each picks one real order of its
//! system from what the world offers it today (okf/features/gates-ordal.md).

use polis_config::{GameMs, Param, Settings};
use polis_core::gates::{Gate, GateId, Order as GateOrder};
use polis_core::ordal::{Buyer, Holder, Means, Order as OrdalOrder, Pace};
use polis_core::rng::Rng;
use polis_core::universe::{Good, SystemRef};
use polis_core::{Command, PlayerId, World};

/// One of `options`, drawn with `random`.
fn draw<T: Clone>(random: &mut Rng, options: &[T]) -> Option<T> {
    let count = u64::try_from(options.len()).ok()?;
    let index = usize::try_from(random.below(count)).ok()?;
    options.get(index).cloned()
}

fn home(world: &World, player: PlayerId) -> Option<SystemRef> {
    world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .map(polis_core::Place::system_ref)
}

/// The nearest system of the home galaxy without a gate from home.
fn unlinked(world: &World, home: SystemRef) -> Option<SystemRef> {
    let star = world.universe.systems.get(&home)?;
    world
        .universe
        .systems
        .iter()
        .filter(|(system, _)| {
            system.galaxy == home.galaxy && **system != home && world.gates.between(home, **system).is_none()
        })
        .min_by_key(|(_, other)| polis_core::gates::drift::length(other.east - star.east, other.south - star.south))
        .map(|(system, _)| *system)
}

/// The order of the gates or of Ordal when `system` is one of them.
#[must_use]
pub fn decide(
    system: polis_core::System,
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<Command> {
    match system {
        polis_core::System::Gates => gates_order(world, settings, moment, player, random),
        polis_core::System::Ordal => ordal_order(world, settings, moment, player, random),
        _ => None,
    }
}

/// An order of the gates for `player` at the gates of its home galaxy: jump,
/// take over, help, or commission one at home.
#[must_use]
pub fn gates_order(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<Command> {
    let home = home(world, player)?;
    let near: Vec<(GateId, &Gate, SystemRef)> = world
        .gates
        .gates
        .iter()
        .filter_map(|(id, gate)| {
            let side = gate.sides.iter().find(|side| side.from.galaxy == home.galaxy)?;
            Some((*id, gate, side.from))
        })
        .collect();
    let mut options = Vec::new();
    let cargo = settings.value(Param::GatesConvoyTons, moment);
    let topup = polis_core::gates::milli(settings.value(Param::GatesTopupBelow, moment));
    for (gate, found, from) in &near {
        if found.is_open() {
            options.push(GateOrder::Jump {
                player,
                gate: *gate,
                from: *from,
                cargo,
            });
        }
        if found.warden.is_none() {
            options.push(GateOrder::TakeOver { player, gate: *gate });
        }
        if found.side(*from).is_some_and(|side| side.condition < topup) {
            options.push(GateOrder::Help {
                player,
                gate: *gate,
                side: *from,
                good: Good::Adamant,
            });
        }
    }
    if let Some(target) = unlinked(world, home) {
        options.push(GateOrder::Commission {
            player,
            from: home,
            target,
        });
    }
    draw(random, &options).map(Command::Gates)
}

/// An order of Ordal for `player`: take it, or, as its holder, mine, sell
/// and calm the miners.
#[must_use]
pub fn ordal_order(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<Command> {
    world.ordal.place?;
    if world.ordal.holder != Holder::Realm(player) {
        // only one siege at a time: wait instead of asking again (testrunde #843)
        let besieged = world.ordal.holder != Holder::Free && world.ordal.siege.is_some();
        return (!besieged).then_some(Command::Ordal(OrdalOrder::Occupy { player }));
    }
    let mut options: Vec<OrdalOrder> = Pace::ALL
        .iter()
        .map(|pace| OrdalOrder::Mine { player, pace: *pace })
        .collect();
    options.push(OrdalOrder::Offer {
        player,
        price: settings.value(Param::OrdalOfferFair, moment),
    });
    if world.ordal.counter.is_some() {
        options.push(OrdalOrder::Accept { player });
    }
    if world.ordal.stock.get(&player).copied().unwrap_or_default() > 0 {
        options.extend([Buyer::Lotsen, Buyer::Kaltmark].map(|buyer| OrdalOrder::Sell { player, buyer }));
    }
    if world.ordal.unrest >= polis_core::gates::milli(settings.value(Param::OrdalSeethe, moment)) {
        options.extend(
            Means::ALL
                .iter()
                .map(|means| OrdalOrder::Calm { player, means: *means }),
        );
    }
    draw(random, &options).map(Command::Ordal)
}

#[cfg(test)]
mod tests {
    use polis_core::System;

    use super::*;

    fn joined(names: &[&str]) -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in names {
            world
                .apply(
                    &settings,
                    GameMs(0),
                    &Command::Join {
                        name: (*name).to_owned(),
                    },
                )
                .unwrap();
        }
        (world, settings)
    }

    #[test]
    fn a_gate_bot_commissions_a_gate_at_home_first() {
        let (mut world, settings) = joined(&["Lea"]);
        let lea = PlayerId(1);
        let home = home(&world, lea).unwrap();
        world
            .gates
            .gates
            .retain(|_, gate| gate.sides.iter().all(|side| side.from.galaxy != home.galaxy));
        let order = gates_order(&world, &settings, GameMs(0), lea, &mut Rng::new(1));
        let Some(Command::Gates(GateOrder::Commission { player, from, target })) = order else {
            panic!("{order:?}")
        };
        assert_eq!((player, from), (lea, home));
        assert_eq!(target.galaxy, home.galaxy);
        assert_ne!(target, home);
        assert_eq!(Some(target), unlinked(&world, home));
        let star = world.universe.systems[&home];
        let nearest = world
            .universe
            .systems
            .iter()
            .filter(|(system, _)| system.galaxy == home.galaxy && **system != home)
            .map(|(_, other)| polis_core::gates::drift::length(other.east - star.east, other.south - star.south))
            .min()
            .unwrap();
        let there = world.universe.systems[&target];
        assert_eq!(
            polis_core::gates::drift::length(there.east - star.east, there.south - star.south),
            nearest
        );
        let mut linked = world.clone();
        let id = linked.gates.next_id();
        linked.gates.gates.insert(
            id,
            Gate::new(home, target, polis_core::gates::Span::Inner, 1, GameMs(0)),
        );
        let next = unlinked(&linked, home).unwrap();
        assert_ne!(next, target, "a linked system is skipped");
        assert_ne!(next, home);
    }

    #[test]
    fn a_gate_bot_uses_the_gates_at_home() {
        let (mut world, settings) = joined(&["Lea"]);
        let lea = PlayerId(1);
        let home = home(&world, lea).unwrap();
        let target = unlinked(&world, home).unwrap();
        world
            .gates
            .gates
            .retain(|_, gate| gate.sides.iter().all(|side| side.from.galaxy != home.galaxy));
        let mut gate = Gate::new(
            home,
            target,
            polis_core::gates::Span::Inner,
            polis_core::gates::milli(40),
            GameMs(0),
        );
        gate.stage = polis_core::gates::Stage::Open;
        let id = world.gates.next_id();
        world.gates.gates.insert(id, gate);
        let mut random = Rng::new(5);
        let mut seen = Vec::new();
        for _ in 0..60 {
            if let Some(Command::Gates(order)) = gates_order(&world, &settings, GameMs(0), lea, &mut random) {
                let kind = match order {
                    GateOrder::Jump { gate, cargo, .. } => {
                        assert_eq!((gate, cargo), (id, 600));
                        "jump"
                    }
                    GateOrder::TakeOver { gate, .. } => {
                        assert_eq!(gate, id);
                        "take"
                    }
                    GateOrder::Help { gate, side, good, .. } => {
                        assert_eq!((gate, side, good), (id, home, Good::Adamant));
                        "help"
                    }
                    GateOrder::Commission { .. } => "commission",
                    other => panic!("{other:?}"),
                };
                if !seen.contains(&kind) {
                    seen.push(kind);
                }
            }
        }
        seen.sort_unstable();
        assert_eq!(seen, vec!["commission", "help", "jump", "take"]);
        for side in &mut world.gates.gates.get_mut(&id).unwrap().sides {
            side.condition = polis_core::gates::milli(80);
        }
        for _ in 0..60 {
            let order = gates_order(&world, &settings, GameMs(0), lea, &mut random);
            assert!(
                !matches!(order, Some(Command::Gates(GateOrder::Help { .. }))),
                "no help at the line"
            );
        }
    }

    #[test]
    fn a_bot_of_another_system_gets_nothing_here() {
        let (world, settings) = joined(&["Lea"]);
        let mut random = Rng::new(2);
        let lea = PlayerId(1);
        assert_eq!(
            decide(
                polis_core::System::Trade,
                &world,
                &settings,
                GameMs(0),
                lea,
                &mut random
            ),
            None
        );
        assert!(matches!(
            decide(
                polis_core::System::Ordal,
                &world,
                &settings,
                GameMs(0),
                lea,
                &mut random
            ),
            Some(Command::Ordal(_))
        ));
        assert!(matches!(
            decide(
                polis_core::System::Gates,
                &world,
                &settings,
                GameMs(0),
                lea,
                &mut random
            ),
            Some(Command::Gates(_))
        ));
        assert_eq!(
            Command::Gates(GateOrder::TakeOver {
                player: lea,
                gate: GateId(1)
            })
            .system(),
            Some(polis_core::System::Gates)
        );
        assert_eq!(
            Command::Ordal(OrdalOrder::Occupy { player: lea }).system(),
            Some(polis_core::System::Ordal)
        );
    }

    #[test]
    fn a_realm_without_a_capital_gives_no_gate_order() {
        let (world, settings) = joined(&[]);
        assert_eq!(
            gates_order(&world, &settings, GameMs(0), PlayerId(1), &mut Rng::new(1)),
            None
        );
        assert_eq!(draw::<i64>(&mut Rng::new(1), &[]), None);
    }

    #[test]
    fn an_ordal_bot_does_not_besiege_a_besieged_ordal() {
        let (mut world, settings) = joined(&["Lea", "Ben", "Cem"]);
        world.ordal.holder = Holder::Realm(PlayerId(2));
        world.ordal.siege = Some(polis_core::ordal::Siege {
            player: PlayerId(3),
            ends: GameMs(1_000),
        });
        for seed in 0..16 {
            assert_eq!(
                ordal_order(&world, &settings, GameMs(0), PlayerId(1), &mut Rng::new(seed)),
                None
            );
        }
        world.ordal.siege = None;
        assert_eq!(
            ordal_order(&world, &settings, GameMs(0), PlayerId(1), &mut Rng::new(1)),
            Some(Command::Ordal(OrdalOrder::Occupy { player: PlayerId(1) }))
        );
    }

    #[test]
    fn an_ordal_bot_takes_ordal_then_works_it() {
        let (mut world, settings) = joined(&["Lea"]);
        let lea = PlayerId(1);
        let mut random = Rng::new(3);
        assert_eq!(
            ordal_order(&world, &settings, GameMs(0), lea, &mut random),
            Some(Command::Ordal(OrdalOrder::Occupy { player: lea }))
        );
        world.ordal.holder = Holder::Realm(lea);
        let mut seen = Vec::new();
        for _ in 0..80 {
            let Some(Command::Ordal(order)) = ordal_order(&world, &settings, GameMs(0), lea, &mut random) else {
                panic!("no order")
            };
            let kind = match order {
                OrdalOrder::Mine { .. } => "mine",
                OrdalOrder::Offer { price, .. } => {
                    assert_eq!(price, 25_000);
                    "offer"
                }
                other => panic!("{other:?}"),
            };
            if !seen.contains(&kind) {
                seen.push(kind);
            }
        }
        assert_eq!(seen.len(), 2);
        world.ordal.counter = Some(27_000);
        world.ordal.stock.insert(lea, 5_000);
        world.ordal.unrest = polis_core::gates::milli(70);
        let mut seen = Vec::new();
        for _ in 0..200 {
            if let Some(Command::Ordal(order)) = ordal_order(&world, &settings, GameMs(0), lea, &mut random) {
                let kind = match order {
                    OrdalOrder::Accept { .. } => "accept",
                    OrdalOrder::Sell { .. } => "sell",
                    OrdalOrder::Calm { .. } => "calm",
                    _ => "other",
                };
                if !seen.contains(&kind) {
                    seen.push(kind);
                }
            }
        }
        seen.sort_unstable();
        assert_eq!(seen, vec!["accept", "calm", "other", "sell"]);
        world.ordal.place = None;
        assert_eq!(ordal_order(&world, &settings, GameMs(0), lea, &mut random), None);
        assert!(System::Ordal.built());
    }
}
