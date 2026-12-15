//! The scenarios of the ground war (B9; okf/features/ground-war.md): the
//! realm of the study, a design, an army, the world „Eisenfall“ onto land on,
//! and the battlefield in the situation each e2e test needs. The names and
//! counts are test data in `server/seeds/ground.json`.

use polis_core::ground::{Armour, ArmyId, Gear, GroundOrder, TroopClass, Weapon};
use polis_core::{Command, Place, PlayerId, World};
use serde::Deserialize;

use super::Seed;
use super::universe::{furnish, worlds};
use crate::game;

/// The scenarios of the ground war.
pub const SCENARIOS: &[&str] = &[
    "bodenkrieg-baukasten",
    "bodenkrieg-landung",
    "bodenkrieg-feld",
    "bodenkrieg-schlacht",
    "bodenkrieg-festung",
    "bodenkrieg-angriff",
];

/// The test data.
const DATA: &str = include_str!("../../../seeds/ground.json");

/// The test data of the scenarios.
#[derive(Clone, Debug, Deserialize)]
pub struct GroundSpec {
    /// The scenario of the worlds whose realm is used.
    pub worlds: String,
    /// The name of the design.
    pub design: String,
    /// The regiments of the army.
    pub regiments: usize,
    /// The name of the world onto land on.
    pub target: String,
    /// The name of the other player.
    pub attacker: String,
    /// The own world the other player lands on.
    pub defended: String,
}

/// The test data.
///
/// # Errors
///
/// Fails when the file does not read.
pub fn spec() -> laravel::Result<GroundSpec> {
    Ok(serde_json::from_str(DATA)?)
}

fn design(player: PlayerId, name: &str) -> Command {
    Command::Ground(GroundOrder::Design {
        player,
        name: name.to_owned(),
        class: TroopClass::Infantry,
        weapon: Weapon::Standard,
        armour: Armour::Standard,
        gear: Gear::Banner,
    })
}

/// The first army of `player`.
fn first_army(world: &World, player: PlayerId) -> Option<ArmyId> {
    world
        .ground
        .armies
        .iter()
        .find(|(_, army)| army.owner == Some(player))
        .map(|(id, _)| *id)
}

/// Raises the army of `player` on `place` from its first design.
async fn army(seed: &Seed, player: PlayerId, place: Place, regiments: usize) -> laravel::Result<()> {
    let round = game::load(seed.round).await?;
    let Some(design) = round
        .world
        .ground
        .designs
        .iter()
        .find(|(_, design)| design.owner == Some(player))
        .map(|(id, _)| *id)
    else {
        return Ok(());
    };
    let mut army = None;
    for _ in 0..regiments {
        let events = seed
            .play(Command::Ground(GroundOrder::Raise {
                player,
                world: place,
                design,
                army,
            }))
            .await?;
        if army.is_none()
            && let Ok(events) = events
        {
            army = events.iter().find_map(|event| match &event.kind {
                polis_core::EventKind::Ground(polis_core::ground::GroundEvent::RegimentRaised { army, .. }) => {
                    Some(*army)
                }
                _ => None,
            });
        }
    }
    Ok(())
}

/// Gives the army of the player fresh steps on `tile` (none: where it stands).
fn ready(world: &mut World, player: PlayerId, tile: Option<u32>) {
    let Some(id) = first_army(world, player) else { return };
    let steps = world.ground.armies.get(&id).map_or(0, |troops| {
        troops.stance.steps(&polis_core::Settings::defaults(), world.settled)
    });
    if let Some(troops) = world.ground.armies.get_mut(&id) {
        troops.steps = steps;
        troops.acted = false;
        if tile.is_some() {
            troops.tile = tile;
        }
    }
}

/// A free tile next onto the fortress of the battlefield of `place`.
fn before_fortress(world: &World, place: Place) -> Option<u32> {
    let field = &world.ground.fronts.get(&place)?.field;
    let taken = world.ground.occupied(place);
    field
        .neighbours(field.fortress())
        .into_iter()
        .find(|tile| !taken.contains(tile))
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let data = spec()?;
    let player = seed.player;
    let specs = worlds(&data.worlds)?;
    seed.edit(move |world| furnish(world, player, &specs)).await?;
    let round = game::load(seed.round).await?;
    let Some(capital) = round.world.players.get(&player).and_then(|seat| seat.capital) else {
        return Ok(());
    };
    if scenario == "bodenkrieg-baukasten" {
        return Ok(());
    }
    if scenario == "bodenkrieg-angriff" {
        return Box::pin(attacked(seed, &data)).await;
    }
    let target = round.world.landing_targets(player).first().copied();
    let Some(target) = target else { return Ok(()) };
    let name = data.target.clone();
    seed.edit(move |world| {
        if let Some(planet) = world.universe.planets.get_mut(&target) {
            planet.name = name;
        }
    })
    .await?;
    let _ = seed.play(design(player, &data.design)).await?;
    Box::pin(army(seed, player, capital, data.regiments)).await?;
    if scenario == "bodenkrieg-landung" {
        return Ok(());
    }
    let round = game::load(seed.round).await?;
    let Some(id) = first_army(&round.world, player) else {
        return Ok(());
    };
    let _ = seed
        .play(Command::Ground(GroundOrder::Land {
            player,
            army: id,
            target,
        }))
        .await?;
    let festung = scenario == "bodenkrieg-festung";
    let fight = scenario == "bodenkrieg-schlacht" || festung;
    seed.edit(move |world| {
        if festung {
            world
                .ground
                .armies
                .retain(|_, troops| !(troops.world == target && troops.owner.is_none()));
        }
        let tile = if fight { before_fortress(world, target) } else { None };
        ready(world, player, tile);
    })
    .await
}

/// The other player lands on an own world of the player that is not its capital.
async fn attacked(seed: &Seed, data: &GroundSpec) -> laravel::Result<()> {
    let player = seed.player;
    let events = seed
        .play(Command::Join {
            name: data.attacker.clone(),
        })
        .await?;
    let Some(other) = events.ok().and_then(|events| {
        events.iter().find_map(|event| match event.kind {
            polis_core::EventKind::Joined { player, .. } => Some(player),
            _ => None,
        })
    }) else {
        return Ok(());
    };
    let round = game::load(seed.round).await?;
    let defended = round
        .world
        .universe
        .worlds_of(player)
        .find(|(_, planet)| planet.name == data.defended)
        .map(|(place, _)| *place);
    let Some(defended) = defended else {
        return Ok(());
    };
    let Some(home) = round.world.players.get(&other).and_then(|seat| seat.capital) else {
        return Ok(());
    };
    seed.edit(move |world| world.universe.reveal(other, defended.system_ref()))
        .await?;
    let _ = seed.play(design(other, &data.design)).await?;
    Box::pin(army(seed, other, home, data.regiments)).await?;
    let round = game::load(seed.round).await?;
    if let Some(id) = first_army(&round.world, other) {
        let _ = seed
            .play(Command::Ground(GroundOrder::Land {
                player: other,
                army: id,
                target: defended,
            }))
            .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use polis_core::{GameMs, Settings};

    use super::*;

    const LEA: PlayerId = PlayerId(1);

    #[test]
    fn the_test_data_reads() {
        let data = spec().unwrap();
        assert!(worlds(&data.worlds).is_ok());
        assert!(data.regiments > 0);
        assert!(!data.target.is_empty() && !data.attacker.is_empty() && !data.defended.is_empty());
        assert!(matches!(
            design(LEA, &data.design),
            Command::Ground(GroundOrder::Design { .. })
        ));
    }

    #[test]
    fn the_helpers_find_ready_and_place_the_army() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        furnish(&mut world, LEA, &worlds(&spec().unwrap().worlds).unwrap());
        assert_eq!(first_army(&world, LEA), None);
        ready(&mut world, LEA, None);
        world.apply(&settings, GameMs(0), &design(LEA, "Linie")).unwrap();
        let capital = world.players[&LEA].capital.unwrap();
        let design_id = *world.ground.designs.keys().next().unwrap();
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Ground(GroundOrder::Raise {
                    player: LEA,
                    world: capital,
                    design: design_id,
                    army: None,
                }),
            )
            .unwrap();
        let army = first_army(&world, LEA).unwrap();
        let target = world.landing_targets(LEA)[0];
        assert_eq!(before_fortress(&world, target), None, "no front, no field");
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Ground(GroundOrder::Land {
                    player: LEA,
                    army,
                    target,
                }),
            )
            .unwrap();
        assert_eq!(world.ground.armies[&army].steps, 0);
        let tile = before_fortress(&world, target).unwrap();
        let field = &world.ground.fronts[&target].field;
        assert!(field.neighbours(field.fortress()).contains(&tile));
        ready(&mut world, LEA, Some(tile));
        let troops = &world.ground.armies[&army];
        assert_eq!(troops.tile, Some(tile));
        assert!(troops.steps > 0 && !troops.acted);
        ready(&mut world, LEA, None);
        assert_eq!(world.ground.armies[&army].tile, Some(tile), "none keeps the tile");
    }
}
