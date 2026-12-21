//! The window „Chronik“ and its „Warum?“ (okf/features/v3-systemic-interplay.md,
//! sections 1 and 5): the facts of the viewer's own realm from every system in
//! one frame, and the chain of causes of one fact back to the act, the law or
//! the rule of the director that began it. The texts are made here; the
//! frontend only draws them (`server/resources/js/windows/Chronik.tsx`).

use polis_core::director;
use polis_core::ledger::{Actor, Cause, Fact, FactId};
use polis_core::politics::Law;
use polis_core::{Command, World};
use serde_json::{Value, json};

use super::{Action, Viewer};

/// The window keys: the list and the chain of one fact.
pub const KEYS: &[&str] = &["chronik", "warum:"];

/// The key of the chain of `id`.
const WHY: &str = "warum:";

/// The `data-actor` of a fact: `spieler:<seat>` or `regie`.
fn actor(actor: Actor) -> String {
    match actor {
        Actor::Player(seat) => format!("spieler:{}", seat.0),
        Actor::Director => "regie".to_owned(),
    }
}

/// The place of a fact: the handle of an own world, `reich` for the realm.
fn place(world: &World, fact: &Fact) -> String {
    fact.place
        .map_or_else(|| "reich".to_owned(), |place| world.universe.handle(place))
}

/// The `data-cause` of a fact; a cause that is a secret fact stays hidden.
fn cause_handle(world: &World, fact: &Fact) -> String {
    match fact.cause {
        Cause::Fact(older) if world.ledger.find(fact.subject, older).is_some_and(|cited| cited.secret) => {
            "fact:verborgen".to_owned()
        }
        ref other => other.handle(),
    }
}

/// One fact as the frontend draws it.
fn line(world: &World, fact: &Fact) -> Value {
    json!({
        "id": fact.id.0,
        "kind": fact.kind.code(),
        "actor": actor(fact.actor),
        "weight": fact.weight,
        "place": place(world, fact),
        "time": fact.time.0,
        "cause": cause_handle(world, fact),
        "major": fact.major,
        "note": fact.note,
        "why": format!("{WHY}{}", fact.id.0),
    })
}

/// What the origin of a chain says: the act, the law with its player, or the
/// rule of the director with what it read (never the day or the clock).
fn origin(viewer: Viewer<'_>, last: &Fact) -> String {
    match &last.cause {
        Cause::Law(code) => {
            let label = Law::ALL
                .iter()
                .find(|statute| statute.code() == code)
                .map_or("?", |statute| statute.label());
            format!("Gesetz „{label}“, gesetzt von {}", viewer.round.name_of(last.subject))
        }
        Cause::Act(seat) => format!("Eine Tat von {}", viewer.round.name_of(*seat)),
        Cause::Rule(_) => match last.inputs {
            Some(inputs) => format!(
                "Regel der Regie: Schwäche des Reiches {} ‰, Stärke der Gruppe {}",
                inputs.weakness, inputs.group
            ),
            None => "Regel der Regie".to_owned(),
        },
        Cause::Fact(_) => "Vergessen".to_owned(),
    }
}

/// What the window shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _tab: Option<&str>) -> Option<Value> {
    let world = viewer.round.world_now();
    if window_key == "chronik" {
        let facts: Vec<Value> = world
            .ledger
            .visible(viewer.seat)
            .into_iter()
            .map(|fact| line(&world, fact))
            .collect();
        return Some(json!({
            "title": "Chronik",
            "facts": facts,
            "pace": director::pace(&viewer.round.settings, viewer.round.game_time()).label(),
        }));
    }
    let id = FactId(window_key.strip_prefix(WHY)?.parse().ok()?);
    let chain = world.ledger.chain(viewer.seat, id);
    let last = chain.steps.last()?;
    let (handle, text) = if chain.broken {
        (
            "vergessen".to_owned(),
            "Vergessen: der Anfang dieser Kette ist aus dem Gedächtnis gefallen".to_owned(),
        )
    } else {
        (last.cause.handle(), origin(viewer, last))
    };
    let steps: Vec<Value> = chain.steps.iter().map(|fact| line(&world, fact)).collect();
    Some(json!({
        "title": "Warum?",
        "steps": steps,
        "origin": { "handle": handle, "text": text },
    }))
}

/// The window has no action of its own.
#[must_use]
pub fn action(_viewer: Viewer<'_>, _action: Action<'_>) -> Option<Result<Command, String>> {
    None
}

#[cfg(test)]
mod tests {
    use polis_core::ledger::{self, Draft, Kind};
    use polis_core::{GameMs, PlayerId, director};
    use serde_json::Value;

    use super::*;
    use crate::game::Round;

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Tom"] {
            round
                .world
                .apply(&round.settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        round
    }

    fn open(round: &Round, seat: u32, key: &str) -> Option<Value> {
        view(
            Viewer {
                round,
                seat: PlayerId(seat),
            },
            key,
            None,
        )
    }

    #[test]
    fn the_list_shows_only_the_own_realm_with_every_handle() {
        let mut round = round();
        ledger::note_law(
            &mut round.world,
            &round.settings,
            GameMs(0),
            PlayerId(1),
            &Law::Taxes,
            2,
            -4,
        );
        director::strike(&mut round.world, &round.settings, PlayerId(1), GameMs(0));
        let secret = round.world.ledger.record(
            &round.settings,
            GameMs(0),
            Draft {
                subject: PlayerId(2),
                actor: Actor::Player(PlayerId(2)),
                kind: Kind::Build,
                weight: 0,
                place: None,
                cause: Cause::Act(PlayerId(2)),
                note: "nur für Tom".to_owned(),
            },
        );
        round.world.ledger.get_mut(PlayerId(2), secret).unwrap().secret = true;
        let lea = open(&round, 1, "chronik").unwrap();
        assert_eq!(lea["pace"], "stetig");
        let facts = lea["facts"].as_array().unwrap();
        assert_eq!(facts.len(), 3, "the law, its mood and the strike");
        let strike = &facts[0];
        assert_eq!(strike["actor"], "regie");
        assert_eq!(strike["kind"], "crisis");
        assert_eq!(strike["major"], true);
        assert!(strike["weight"].as_i64().unwrap() < 0);
        assert_eq!(strike["cause"], format!("rule:{}", director::RULE));
        assert_eq!(strike["why"], format!("warum:{}", strike["id"]));
        let law = &facts[2];
        assert_eq!(law["actor"], "spieler:1");
        assert_eq!(law["cause"], "law:steuer");
        assert_eq!(law["major"], false);
        assert!(!lea.to_string().contains("nur für Tom"));
        let tom = open(&round, 2, "chronik").unwrap();
        assert_eq!(tom["facts"].as_array().unwrap().len(), 0);
        assert!(open(&round, 1, &format!("warum:{}", secret.0)).is_none());
    }

    #[test]
    fn warum_walks_to_the_law_and_to_the_rule() {
        let mut round = round();
        ledger::note_law(
            &mut round.world,
            &round.settings,
            GameMs(0),
            PlayerId(1),
            &Law::Taxes,
            2,
            -4,
        );
        let strike = director::strike(&mut round.world, &round.settings, PlayerId(1), GameMs(0));
        let mood = round.world.ledger.facts[&PlayerId(1)][1].id;
        let chain = open(&round, 1, &format!("warum:{}", mood.0)).unwrap();
        assert_eq!(chain["steps"].as_array().unwrap().len(), 2);
        assert_eq!(chain["origin"]["handle"], "law:steuer");
        let text = chain["origin"]["text"].as_str().unwrap();
        assert!(text.contains("Steuern") && text.contains("Lea"), "{text}");
        let event = open(&round, 1, &format!("warum:{}", strike.0)).unwrap();
        assert_eq!(event["origin"]["handle"], format!("rule:{}", director::RULE));
        let text = event["origin"]["text"].as_str().unwrap();
        assert!(
            text.contains("Schwäche des Reiches") && text.contains("Stärke der Gruppe"),
            "{text}"
        );
        assert!(!text.contains("Lea"));
        assert!(
            open(&round, 2, &format!("warum:{}", mood.0)).is_none(),
            "not a fact of Tom"
        );
        assert!(open(&round, 1, "warum:abc").is_none());
        assert!(open(&round, 1, "warum:999").is_none());
    }

    #[test]
    fn a_forgotten_cause_ends_the_chain_with_a_note_and_an_act_names_its_player() {
        let mut round = round();
        let first = round.world.ledger.record(
            &round.settings,
            GameMs(0),
            Draft {
                subject: PlayerId(1),
                actor: Actor::Player(PlayerId(1)),
                kind: Kind::Build,
                weight: 0,
                place: None,
                cause: Cause::Act(PlayerId(1)),
                note: "Mine".to_owned(),
            },
        );
        let act = open(&round, 1, &format!("warum:{}", first.0)).unwrap();
        assert_eq!(act["origin"]["text"], "Eine Tat von Lea");
        let second = round.world.ledger.record(
            &round.settings,
            GameMs(0),
            Draft {
                subject: PlayerId(1),
                actor: Actor::Player(PlayerId(1)),
                kind: Kind::Mood,
                weight: -1,
                place: None,
                cause: Cause::Fact(first),
                note: "Folge".to_owned(),
            },
        );
        round.world.ledger.facts.get_mut(&PlayerId(1)).unwrap().remove(0);
        let broken = open(&round, 1, &format!("warum:{}", second.0)).unwrap();
        assert_eq!(broken["origin"]["handle"], "vergessen");
        assert!(broken["origin"]["text"].as_str().unwrap().starts_with("Vergessen"));
    }

    #[test]
    fn the_window_has_no_action() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let act = Action {
            window: "chronik",
            name: "x",
            argument: "",
        };
        assert!(action(viewer, act).is_none());
    }
}
