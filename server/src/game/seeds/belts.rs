//! The scenario of the asteroid belts (belts part 2, §12, E/v3-politics/6,
//! `e2e/guertel.spec.ts`): Lea's capital Aurelia (handle `aur`, without an
//! Adamant drill, so what grows comes from the belt) lies in a system with a
//! free asteroid belt that is already open (`sky.belt_open_ms` passed); a
//! fleet of Lea with a Bergungsschiff stands at Aurelia; a second realm
//! „Kaltmark“ (login `kaltmark`) knows the system and holds no world there.
//!

use std::collections::BTreeMap;

use laravel::db;
use polis_core::fleets::battle::Focus;
use polis_core::fleets::design::Hull;
use polis_core::fleets::{Fleet, Model, Stance, Task};
use polis_core::universe::{Facility, Good, PlanetKind, StarKind, SystemSky};
use polis_core::{GameMs, Param, PlayerId, Settings, World};

use super::Seed;
use super::universe::{WorldSpec, furnish};
use crate::game;

/// The scenarios of the asteroid belts.
pub const SCENARIOS: &[&str] = &["guertel"];

/// The name of the second realm of the scenario.
pub const RIVAL: &str = "Kaltmark";

/// Sets the situation up in a world where Lea (`player`) and [`RIVAL`]
/// (the next seat) have joined.
pub fn set_up(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) {
    let value = |param| settings.value(param, moment);
    let aurelia = WorldSpec {
        name: "Aurelia".to_owned(),
        capital: true,
        kind: PlanetKind::Normal,
        slots: value(Param::WorldsCapitalSlots),
        stock: BTreeMap::from([(Good::Adamant, value(Param::WorldsStartAdamant))]),
        facilities: BTreeMap::from([(Facility::SunCathedral, value(Param::WorldsStartCathedralLevel))]),
        workshops: Vec::new(),
        wants: BTreeMap::new(),
    };
    furnish(world, player, &[aurelia]);
    let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) else {
        return;
    };
    let system = capital.system_ref();
    for entry in world.universe.sky.values_mut() {
        entry.belt = false;
    }
    world.universe.sky.insert(
        system,
        SystemSky {
            kind: StarKind::YellowDwarf,
            belt: true,
        },
    );
    world.universe.belt_claims.clear();
    world.navy.add_fleet(Fleet {
        owner: player,
        name: "Bergung".to_owned(),
        home: capital,
        place: capital,
        ships: BTreeMap::from([(Model::Standard(Hull::Salvage), 1)]),
        stance: Stance::Hold,
        focus: Focus::Small,
        commander: None,
        task: Task::Idle,
    });
    let rival = PlayerId(player.0 + 1);
    if world.players.contains_key(&rival) {
        world.universe.reveal(rival, system);
    }
}

/// Seeds `scenario`: the belt is open from the start of the round.
///
/// # Errors
///
/// Fails when the store does.
pub async fn seed(_scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let id = seed.round;
    db::transaction(async |transaction| {
        let mut round = game::lock(transaction, id).await?;
        // The numbers of the sky are fixed for a round; the scenario opens its belt itself.
        let _ = round.settings.change(Param::SkyBeltOpenMs, 0, GameMs(0), false);
        game::save(transaction, &round).await
    })
    .await?;
    let player = seed.player;
    seed.edit_with(move |world, settings, moment| set_up(world, settings, moment, player))
        .await
}

#[cfg(test)]
mod tests {
    use polis_core::fleets::Model;
    use polis_core::fleets::design::Hull;
    use polis_core::{Command, Facility};

    use super::*;

    #[test]
    fn the_belt_scenario_puts_a_salvage_ship_at_a_free_open_belt() {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", RIVAL] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let lea = PlayerId(1);
        let rival = PlayerId(2);
        set_up(&mut world, &settings, GameMs(0), lea);
        let capital = world.players[&lea].capital.unwrap();
        let system = capital.system_ref();
        let aurelia = &world.universe.planets[&capital];
        assert_eq!(aurelia.name, "Aurelia");
        assert_eq!(world.universe.handle(capital), "aur");
        assert_eq!(
            aurelia.level(Facility::AdamantDrill),
            0,
            "what grows comes from the belt"
        );
        assert!(world.universe.sky.get(&system).is_some_and(|sky| sky.belt));
        assert!(world.universe.belt_claims.is_empty(), "the belt is free");
        assert!(
            world.navy.fleets_of(lea).any(|(_, fleet)| fleet.place == capital
                && fleet.ships.get(&Model::Standard(Hull::Salvage)).copied().unwrap_or(0) > 0),
            "a Bergungsschiff of Lea at Aurelia"
        );
        assert!(world.universe.knows(rival, system), "Kaltmark knows the system");
        assert_eq!(
            world
                .universe
                .worlds_of(rival)
                .filter(|(place, _)| place.system_ref() == system)
                .count(),
            0,
            "Kaltmark holds no world there"
        );
    }
}
