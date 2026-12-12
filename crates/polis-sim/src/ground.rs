//! The bot of the ground war: it designs a regiment, fills an army on its
//! capital, lands it on the nearest known world without a realm's capital,
//! marches on the fortress and attacks what stands in the way with a tactic
//! drawn at random, so the KPIs see every tactic.

use polis_config::{GameMs, Param, Settings};
use polis_core::ground::{Armour, ArmyId, Gear, GroundOrder, Support, Tactic, TroopClass, Weapon};
use polis_core::rng::Rng;
use polis_core::{PlayerId, World};

fn pick<T: Copy>(random: &mut Rng, choices: &[T]) -> T {
    let index = usize::try_from(random.below(choices.len() as u64)).unwrap_or_default();
    choices[index]
}

/// The order of this step for `player`, if it has one.
#[must_use]
pub fn order(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<GroundOrder> {
    let ground = &world.ground;
    let owned = |owner: Option<PlayerId>| owner == Some(player);
    let Some((design, _)) = ground.designs.iter().find(|(_, design)| owned(design.owner)) else {
        return Some(GroundOrder::Design {
            player,
            name: "Linie".to_owned(),
            class: pick(random, TroopClass::ALL),
            weapon: pick(random, Weapon::ALL),
            armour: pick(random, Armour::ALL),
            gear: pick(random, Gear::ALL),
        });
    };
    let armies: Vec<ArmyId> = ground
        .armies
        .iter()
        .filter(|(_, army)| owned(army.owner))
        .map(|(id, _)| *id)
        .collect();
    for army in &armies {
        if let Some(step) = campaign(world, settings, moment, player, *army, random) {
            return Some(step);
        }
    }
    let capital = world.players.get(&player)?.capital?;
    let full = settings.value(Param::GroundArmyRegimentsMax, moment);
    let garrison = armies.iter().copied().find(|army| {
        ground
            .armies
            .get(army)
            .is_some_and(|troops| troops.world == capital && troops.tile.is_none())
    });
    if let Some(army) = garrison {
        let size = ground.armies.get(&army).map_or(0, |troops| troops.regiments.len());
        if i64::try_from(size).unwrap_or(i64::MAX) >= full {
            return world.landing_targets(player).first().map(|goal| GroundOrder::Land {
                player,
                army,
                target: *goal,
            });
        }
    }
    Some(GroundOrder::Raise {
        player,
        world: capital,
        design: *design,
        army: garrison,
    })
}

/// A step of an army on a battlefield: attack what is in reach, else march
/// towards the fortress.
fn campaign(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    army: ArmyId,
    random: &mut Rng,
) -> Option<GroundOrder> {
    let troops = world.ground.armies.get(&army)?;
    let tile = troops.tile?;
    if troops.steps < 1 {
        return None;
    }
    if let Some(enemy) = world.ground_targets(settings, moment, army).first() {
        return Some(GroundOrder::Attack {
            player,
            army,
            target: *enemy,
            tactic: pick(random, Tactic::ALL),
            support: pick(random, &[None, Some(Support::Orbital), Some(Support::Smoke)]),
        });
    }
    let field = &world.ground.fronts.get(&troops.world)?.field;
    let fortress = field.fortress();
    let here = field.distance(tile, fortress);
    world
        .ground_reach(settings, moment, army)
        .into_keys()
        .map(|spot| (field.distance(spot, fortress), spot))
        .filter(|(distance, _)| *distance < here)
        .min()
        .map(|(_, spot)| GroundOrder::March {
            player,
            army,
            tile: spot,
        })
}

#[cfg(test)]
mod tests {
    use polis_core::{Command, EventKind, ground::GroundEvent};

    use super::*;

    #[test]
    fn a_bot_goes_to_war() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Bot".to_owned() })
            .unwrap();
        let mut random = Rng::new(4);
        let mut kinds = Vec::new();
        let hour = settings.value(Param::GroundTurnMs, GameMs(0));
        for step in 0..400 {
            let moment = GameMs(step * hour / 4);
            let Some(order) = order(&world, &settings, moment, PlayerId(1), &mut random) else {
                continue;
            };
            if let Ok(events) = world.apply(&settings, moment, &Command::Ground(order)) {
                kinds.extend(events.into_iter().map(|event| event.kind));
            }
        }
        let has = |test: fn(&GroundEvent) -> bool| {
            kinds
                .iter()
                .any(|kind| matches!(kind, EventKind::Ground(event) if test(event)))
        };
        assert!(has(|event| matches!(event, GroundEvent::Designed { .. })));
        assert!(has(|event| matches!(event, GroundEvent::RegimentRaised { .. })));
        assert!(has(|event| matches!(event, GroundEvent::Landed { .. })));
        assert!(has(|event| matches!(event, GroundEvent::Marched { .. })));
        assert!(has(|event| matches!(event, GroundEvent::BattleFought { .. })));
    }

    #[test]
    fn no_seat_no_order_beyond_the_design() {
        let settings = Settings::defaults();
        let world = World::default();
        let mut random = Rng::new(1);
        assert!(matches!(
            order(&world, &settings, GameMs(0), PlayerId(1), &mut random),
            Some(GroundOrder::Design { .. })
        ));
    }
}
