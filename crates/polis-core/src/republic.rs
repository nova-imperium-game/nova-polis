//! The republic (ideas §91, after „Silk & Silver“): a form of rule of one
//! world and a law of the whole realm (owner, 2026-12-14).
//!
//! In both the houses the realm has met vote, and the standing of a house
//! towards the realm is its vote: on a republic world they choose the
//! governor, under the law „Republik“ they choose the next ruler instead of
//! the heir, and a will has no force. Every count is read from the world as it
//! stands, so the election always shows the votes of the moment.

use crate::houses::{Candidate, HouseId};
use crate::politics::{Form, Law, polity};
use crate::universe::Place;
use crate::world::{PlayerId, World};

/// One house and its votes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vote {
    /// The house.
    pub house: HouseId,
    /// Its votes: its standing towards the realm.
    pub votes: i64,
}

/// Whether the world at `place` is a republic.
#[must_use]
pub fn is_republic(world: &World, place: Place) -> bool {
    polity(world, place).form == Form::Republic
}

/// Whether the law „Republik“ holds in the realm of `player`: the houses
/// choose the next ruler.
#[must_use]
pub fn elects_ruler(world: &World, player: PlayerId) -> bool {
    world
        .politics
        .realms
        .get(&player)
        .is_some_and(|realm| realm.option_of(Law::Republic) > 0)
}

/// The candidate a house votes for: a house of trade or of peace wants the
/// merchant, a house of war or of old empire the general; a brood without a
/// court does not vote.
#[must_use]
pub fn favours(house: HouseId) -> Option<Candidate> {
    match house {
        HouseId::Veyr | HouseId::Thal => Some(Candidate::Nephew),
        HouseId::Askar | HouseId::Nekh => Some(Candidate::Daughter),
        HouseId::Skarr | HouseId::Bund => None,
    }
}

/// The houses that vote in the realm of `player`: met, greeted and with a
/// court, in the order of the houses.
#[must_use]
pub fn electors(world: &World, player: PlayerId) -> Vec<Vote> {
    world.houses.realms.get(&player).map_or_else(Vec::new, |realm| {
        realm
            .houses
            .iter()
            .filter(|(house, relation)| relation.greeted && favours(**house).is_some())
            .map(|(house, relation)| Vote {
                house: *house,
                votes: relation.standing,
            })
            .collect()
    })
}

/// The house that names the governor of a republic world of `player`: the
/// one with the most votes; on a tie the house met first. `None` while no
/// house votes.
#[must_use]
pub fn governor(world: &World, player: PlayerId) -> Option<Vote> {
    electors(world, player)
        .into_iter()
        .reduce(|best, next| if next.votes > best.votes { next } else { best })
}

/// The votes for each heir under the law „Republik“, the daughter first.
#[must_use]
pub fn tally(world: &World, player: PlayerId) -> Vec<(Candidate, i64)> {
    let ballots = electors(world, player);
    [Candidate::Daughter, Candidate::Nephew]
        .into_iter()
        .map(|candidate| {
            let votes = ballots
                .iter()
                .filter(|vote| favours(vote.house) == Some(candidate))
                .map(|vote| vote.votes)
                .sum();
            (candidate, votes)
        })
        .collect()
}

/// The heir the houses elect now: the most votes; on a tie the merchant, who
/// also follows when there is no will.
#[must_use]
pub fn elected(world: &World, player: PlayerId) -> (Candidate, i64) {
    tally(world, player)
        .into_iter()
        .reduce(|best, next| if next.1 >= best.1 { next } else { best })
        .unwrap_or((Candidate::Nephew, 0))
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Settings};

    use super::*;
    use crate::houses::{Relation, Stance, settle};
    use crate::politics::realm_mut;
    use crate::world::Command;

    fn founded() -> World {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        settle(&mut world, &settings, GameMs(0));
        world
    }

    fn meet(world: &mut World, house: HouseId, standing: i64, greeted: bool) {
        let relation = Relation {
            appeared: GameMs(0),
            greeted,
            stance: Stance::Neutral,
            standing,
            claim: None,
            plea: None,
            last_plea: GameMs(0),
            last_tribute: GameMs(0),
            council_seat: false,
            levied: false,
        };
        let realm = world.houses.realms.get_mut(&PlayerId(1)).unwrap();
        realm.houses.insert(house, relation);
    }

    #[test]
    fn only_greeted_houses_with_a_court_vote() {
        let mut world = founded();
        assert_eq!(electors(&world, PlayerId(1)), Vec::new());
        assert_eq!(governor(&world, PlayerId(1)), None);
        meet(&mut world, HouseId::Askar, 56, true);
        meet(&mut world, HouseId::Veyr, 30, false);
        meet(&mut world, HouseId::Skarr, 90, true);
        let voters = electors(&world, PlayerId(1));
        assert_eq!(
            voters,
            [Vote {
                house: HouseId::Askar,
                votes: 56
            }]
        );
        assert_eq!(electors(&world, PlayerId(2)), Vec::new());
    }

    #[test]
    fn the_house_with_the_most_votes_names_the_governor() {
        let mut world = founded();
        meet(&mut world, HouseId::Veyr, 40, true);
        meet(&mut world, HouseId::Askar, 56, true);
        meet(&mut world, HouseId::Nekh, 22, true);
        assert_eq!(
            governor(&world, PlayerId(1)).map(|vote| vote.house),
            Some(HouseId::Askar)
        );
        meet(&mut world, HouseId::Veyr, 56, true);
        assert_eq!(
            governor(&world, PlayerId(1)).map(|vote| vote.house),
            Some(HouseId::Veyr),
            "a tie goes to the house met first"
        );
    }

    #[test]
    fn the_houses_elect_the_heir_they_favour() {
        let mut world = founded();
        assert_eq!(elected(&world, PlayerId(1)), (Candidate::Nephew, 0), "nobody votes");
        meet(&mut world, HouseId::Askar, 56, true);
        meet(&mut world, HouseId::Nekh, 22, true);
        meet(&mut world, HouseId::Veyr, 70, true);
        assert_eq!(
            tally(&world, PlayerId(1)),
            [(Candidate::Daughter, 78), (Candidate::Nephew, 70)]
        );
        assert_eq!(elected(&world, PlayerId(1)), (Candidate::Daughter, 78));
        meet(&mut world, HouseId::Thal, 8, true);
        assert_eq!(
            elected(&world, PlayerId(1)),
            (Candidate::Nephew, 78),
            "a tie: the merchant"
        );
    }

    #[test]
    fn each_house_favours_one_heir_or_none() {
        assert_eq!(favours(HouseId::Veyr), Some(Candidate::Nephew));
        assert_eq!(favours(HouseId::Thal), Some(Candidate::Nephew));
        assert_eq!(favours(HouseId::Askar), Some(Candidate::Daughter));
        assert_eq!(favours(HouseId::Nekh), Some(Candidate::Daughter));
        assert_eq!(favours(HouseId::Skarr), None);
    }

    #[test]
    fn under_the_law_the_elected_heir_follows_and_a_will_has_no_force() {
        let settings = Settings::defaults();
        let mut world = founded();
        meet(&mut world, HouseId::Askar, 56, true);
        let open = crate::houses::danger(&world, &settings, GameMs(0), PlayerId(1)).value;
        realm_mut(&mut world, PlayerId(1)).laws.insert(Law::Republic, 1);
        let elected_danger = crate::houses::danger(&world, &settings, GameMs(0), PlayerId(1)).value;
        assert_eq!(
            open - elected_danger,
            settings.value(polis_config::Param::HousesDangerOpen, GameMs(0)),
            "an election leaves the succession not open"
        );
        let will = Command::Houses(crate::houses::HouseCommand::NameHeir {
            player: PlayerId(1),
            candidate: Candidate::Nephew,
        });
        assert!(world.apply(&settings, GameMs(0), &will).is_err(), "no will");
        let dies = world.houses.realms[&PlayerId(1)].death(&settings);
        // unanswered envoys cost standing over a life: the votes of the hour count
        settle(&mut world, &settings, GameMs(dies.0 - 1));
        meet(&mut world, HouseId::Askar, 56, true);
        meet(&mut world, HouseId::Veyr, 40, true);
        for relation in world.houses.realms.get_mut(&PlayerId(1)).unwrap().houses.values_mut() {
            relation.last_plea = GameMs(dies.0 - 1);
        }
        world.houses.quiet.forget();
        assert_eq!(elected(&world, PlayerId(1)), (Candidate::Daughter, 56));
        settle(&mut world, &settings, dies);
        let realm = &world.houses.realms[&PlayerId(1)];
        assert_eq!(realm.generation, 1);
        let mut before = realm.clone();
        before.generation -= 1;
        assert_eq!(
            realm.ruler.name,
            before.candidate_name(PlayerId(1), Candidate::Daughter),
            "Askar voted for the general"
        );
    }

    #[test]
    fn without_the_law_the_will_decides() {
        let settings = Settings::defaults();
        let mut world = founded();
        meet(&mut world, HouseId::Askar, 56, true);
        let will = Command::Houses(crate::houses::HouseCommand::NameHeir {
            player: PlayerId(1),
            candidate: Candidate::Nephew,
        });
        world.apply(&settings, GameMs(0), &will).unwrap();
        let dies = world.houses.realms[&PlayerId(1)].death(&settings);
        settle(&mut world, &settings, dies);
        let realm = &world.houses.realms[&PlayerId(1)];
        let mut before = realm.clone();
        before.generation -= 1;
        assert_eq!(realm.ruler.name, before.candidate_name(PlayerId(1), Candidate::Nephew));
    }

    #[test]
    fn a_feast_on_a_republic_counts_more() {
        let settings = Settings::defaults();
        let mut world = founded();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let cost = settings.value(polis_config::Param::PoliticsFeastCost, GameMs(0));
        if let Some(planet) = world.universe.planets.get_mut(&capital) {
            planet.stock.insert(crate::universe::Good::Psikristall, cost);
        }
        let feast = settings.value(polis_config::Param::PoliticsFeastMood, GameMs(0));
        let share = settings.value(polis_config::Param::PoliticsRepublicFeastShare, GameMs(0));
        let weight = |world: &World| crate::politics::orders::feast_weight(world, &settings, GameMs(0), capital);
        assert_eq!(weight(&world), feast);
        world.politics.make_mut().worlds.entry(capital).or_default().form = Form::Republic;
        assert_eq!(weight(&world), feast * share / crate::universe::PER_MILLE);
        assert!(weight(&world) > feast);
        let order = Command::Politics {
            player: PlayerId(1),
            order: crate::politics::Order::Measure {
                world: capital,
                measure: crate::politics::Measure::Feast,
            },
        };
        world.apply(&settings, GameMs(0), &order).unwrap();
        let memory = world.politics.worlds[&capital].memories.last().copied().unwrap();
        assert_eq!(memory.cause, crate::politics::Cause::Feast);
        assert_eq!(memory.weight, weight(&world));
    }

    #[test]
    fn the_law_and_the_form_are_read_from_politics() {
        let mut world = founded();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        assert!(!elects_ruler(&world, PlayerId(1)));
        assert!(!is_republic(&world, capital));
        realm_mut(&mut world, PlayerId(1)).laws.insert(Law::Republic, 1);
        world.politics.make_mut().worlds.entry(capital).or_default().form = Form::Republic;
        assert!(elects_ruler(&world, PlayerId(1)));
        assert!(is_republic(&world, capital));
        assert!(!elects_ruler(&world, PlayerId(2)));
    }
}
