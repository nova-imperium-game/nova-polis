//! The scenarios of the houses, the succession and influence: the realm of the
//! study (Aurelia, Kestrel, Nox) with the houses and corridors of each
//! scenario. The numbers are test data of the study, not numbers of the game.

use polis_core::houses::{HouseId, Plea, Realm, Relation, Stance};
use polis_core::influence::{Corridor, Lane};
use polis_core::outside::Storm;
use polis_core::politics::{self, Form, Law};
use polis_core::universe::{Good, SystemRef};
use polis_core::{GameMs, Param, Place, PlayerId, Settings, World};

use super::Seed;
use super::universe::{furnish, worlds};

/// The scenarios of the houses and of influence.
pub const SCENARIOS: &[&str] = &[
    "erbstreit",
    "haus-bittet",
    "thronfolge",
    "einfluss-umstritten",
    "einfluss-system",
    "leuchtfeuer",
    "sturm-von-aussen",
    "republik-welt",
    "republik-reich",
];

/// The realm of the study in the worlds of the scenario „lager-voll“.
const REALM: &str = "lager-voll";

/// The study's corridors and houses (studie-v3 jsZ32, jsZ48): home, a
/// plundered route to `near` where a power holds a share, on to `beyond`.
const DATA: &str = include_str!("../../../seeds/houses.json");

/// The test data of the study.
#[derive(Clone, Debug, serde::Deserialize)]
struct Study {
    near: String,
    beyond: String,
    route: String,
    power: String,
    near_share: i64,
    beyond_share: i64,
    psikristall: i64,
    askar_standing: i64,
    nekh_standing: i64,
    storm_fallen: u32,
    nox_mood: i64,
}

fn study() -> Option<Study> {
    serde_json::from_str(DATA).ok()
}

fn system(text: &str) -> Option<SystemRef> {
    text.parse().ok()
}

/// Moves the capital of `player` into galaxy 1, away from the systems of the
/// study, so its corridors are jumps and not the stream.
fn move_home(world: &mut World, player: PlayerId, data: &Study) -> Option<Place> {
    let galaxy = system(&data.near)?.galaxy;
    let avoid = [data.near.as_str(), data.beyond.as_str()];
    let former = world.players.get(&player)?.capital?;
    if former.galaxy == galaxy && !avoid.contains(&former.system_ref().to_string().as_str()) {
        return Some(former);
    }
    let home = *world.universe.planets.iter().find_map(|(place, planet)| {
        let text = place.system_ref().to_string();
        (place.galaxy == galaxy && planet.owner.is_none() && !avoid.contains(&text.as_str())).then_some(place)
    })?;
    let moved = world.universe.planets.get(&former)?.clone();
    world.universe.grant(former, None);
    world.universe.grant(home, Some(player));
    let planet = world.universe.planets.get_mut(&home)?;
    planet.stock = moved.stock;
    planet.facilities = moved.facilities;
    planet.slots = moved.slots;
    if let Some(seat) = world.players.get_mut(&player) {
        seat.capital = Some(home);
    }
    Some(home)
}

/// The corridors and shares of the study for `player`.
pub fn study_influence(world: &mut World, player: PlayerId) {
    let Some(data) = study() else {
        return;
    };
    let (Some(near), Some(beyond), Some(home)) = (
        system(&data.near),
        system(&data.beyond),
        move_home(world, player, &data),
    ) else {
        return;
    };
    for (from, until, plundered) in [(home.system_ref(), near, true), (near, beyond, false)] {
        world.influence.corridors.push(Corridor {
            owner: player,
            from,
            until,
            lane: Lane::Trade,
            name: data.route.clone(),
            plundered,
            escorted: false,
            torn: false,
        });
    }
    for (place, share) in [(near, data.near_share), (beyond, data.beyond_share)] {
        world
            .influence
            .powers
            .entry(place)
            .or_default()
            .insert(data.power.clone(), share);
        world.universe.reveal(player, place);
    }
    if let Some(planet) = world.universe.planets.get_mut(&home) {
        planet.stock.insert(Good::Psikristall, data.psikristall);
    }
}

pub(crate) fn relation(moment: GameMs, stance: Stance, standing: i64, claim: Option<Place>) -> Relation {
    Relation {
        appeared: moment,
        greeted: true,
        stance,
        standing,
        claim,
        plea: None,
        last_plea: moment,
        last_tribute: moment,
        council_seat: false,
        levied: false,
    }
}

fn realm_of(world: &mut World, player: PlayerId) -> Option<&mut Realm> {
    world.houses.realms.get_mut(&player)
}

/// The houses of the study: Askar a vassal, Nekh-Amun a rival with a claim on
/// Nox; the envoys of Askar wait when `plea` is set.
pub fn study_houses(world: &mut World, settings: &Settings, player: PlayerId, plea: bool) {
    let moment = world.settled;
    let claimed = world.universe.by_handle(player, "nox");
    let Some(data) = study() else {
        return;
    };
    let Some(realm) = realm_of(world, player) else {
        return;
    };
    let mut askar = relation(moment, Stance::Vassal, data.askar_standing, None);
    if plea {
        askar.plea = Some(Plea {
            asked: moment,
            deadline: GameMs(moment.0 + settings.value(Param::HousesPleaDeadlineMs, moment)),
            stance: Stance::Vassal,
        });
    }
    realm.houses.insert(HouseId::Askar, askar);
    realm.houses.insert(
        HouseId::Nekh,
        relation(moment, Stance::Rival, data.nekh_standing, claimed),
    );
}

/// The republic of §91: Nox becomes a republic world, or the realm takes the
/// law „Republik“.
fn republic(world: &mut World, player: PlayerId, on_world: bool) {
    if on_world {
        if let Some(nox) = world.universe.by_handle(player, "nox") {
            world.politics.make_mut().worlds.entry(nox).or_default().form = Form::Republic;
        }
    } else {
        politics::realm_mut(world, player).laws.insert(Law::Republic, 1);
    }
}

/// Nox murmurs (study jsZ32): its mood lies below `houses.mood_loyal`, so it
/// would follow Nekh-Amun, who claims it.
fn murmur(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) {
    let (Some(data), Some(nox)) = (study(), world.universe.by_handle(player, "nox")) else {
        return;
    };
    super::politics::tune(world, settings, moment, nox, data.nox_mood);
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let specs = worlds(REALM)?;
    let player = seed.player;
    let scenario = scenario.to_owned();
    seed.edit_with(move |world, settings, moment| {
        // the realm exists from the first settled moment
        *world = world.as_of(settings, moment);
        match scenario.as_str() {
            "einfluss-umstritten" | "einfluss-system" | "leuchtfeuer" => study_influence(world, player),
            "haus-bittet" => {
                furnish(world, player, &specs);
                study_houses(world, settings, player, true);
            }
            "sturm-von-aussen" => {
                furnish(world, player, &specs);
                world.storm = study().map(|data| Storm {
                    appeared: moment,
                    fallen: data.storm_fallen,
                });
            }
            "erbstreit" => {
                furnish(world, player, &specs);
                study_houses(world, settings, player, false);
                murmur(world, settings, moment, player);
            }
            "republik-welt" | "republik-reich" => {
                furnish(world, player, &specs);
                study_houses(world, settings, player, false);
                republic(world, player, scenario == "republik-welt");
            }
            _ => furnish(world, player, &specs),
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use polis_core::Command;
    use polis_core::houses::danger;

    use super::*;

    fn realm() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let mut world = world.as_of(&settings, GameMs(0));
        furnish(&mut world, PlayerId(1), &worlds(REALM).unwrap());
        (world, settings)
    }

    #[test]
    fn the_dispute_of_the_study_threatens() {
        let (mut world, settings) = realm();
        study_houses(&mut world, &settings, PlayerId(1), false);
        murmur(&mut world, &settings, GameMs(0), PlayerId(1));
        let peril = danger(&world, &settings, GameMs(0), PlayerId(1));
        assert_eq!(peril.level, polis_core::houses::Alarm::Dispute, "{peril:?}");
        assert!(
            peril
                .reasons
                .iter()
                .any(|reason| reason.contains("Nekh-Amun erhebt Anspruch auf Nox"))
        );
        let sides = polis_core::houses::sides(&world, &settings, GameMs(0), PlayerId(1));
        assert!(
            sides
                .iter()
                .any(|side| side.follows == Some(polis_core::houses::HouseId::Nekh)),
            "Nox follows the claimant: {sides:?}"
        );
    }

    #[test]
    fn the_influence_of_the_study_lies_in_galaxy_one() {
        let (mut world, _) = realm();
        study_influence(&mut world, PlayerId(1));
        let home = world.players[&PlayerId(1)].capital.unwrap();
        assert_eq!(home.galaxy, 1);
        assert_eq!(world.universe.planets[&home].owner, Some(PlayerId(1)));
        assert_eq!(world.influence.corridors.len(), 1 + 1);
    }
}
