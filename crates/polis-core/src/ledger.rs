//! The ledger of facts (okf/features/v3-systemic-interplay.md, sections 1, 2,
//! 5 and 6): one record of what happened to a realm, with its actor, its
//! weight and its cause, so every system writes the same kind of fact and
//! „Warum?“ can walk the chain of causes back to the act, the law or the
//! rule of the director that began it.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::universe::Place;
use crate::world::PlayerId;

/// The number of a fact; later facts have higher numbers, so a cause is
/// always older than its consequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct FactId(pub u64);

/// Who did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Actor {
    /// A player, by seat.
    Player(PlayerId),
    /// The event director of the round.
    Director,
}

/// What led to a fact.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    /// Another fact of the same realm.
    Fact(FactId),
    /// A law, by its code.
    Law(String),
    /// An act of a player.
    Act(PlayerId),
    /// A named rule, such as the one of the director.
    Rule(String),
}

impl Cause {
    /// The cause as the handle `data-cause` carries: `fact:3`, `law:steuer`,
    /// `act:1`, `rule:regie-bedraengnis`.
    #[must_use]
    pub fn handle(&self) -> String {
        match self {
            Cause::Fact(id) => format!("fact:{}", id.0),
            Cause::Law(code) => format!("law:{code}"),
            Cause::Act(seat) => format!("act:{}", seat.0),
            Cause::Rule(name) => format!("rule:{name}"),
        }
    }
}

/// The kinds of facts; the list is open to extension by data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A law was enacted.
    Law,
    /// A building went up.
    Build,
    /// A mood moved.
    Mood,
    /// The director struck.
    Crisis,
}

impl Kind {
    /// The code in `data-kind`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Kind::Law => "law",
            Kind::Build => "build",
            Kind::Mood => "mood",
            Kind::Crisis => "crisis",
        }
    }
}

/// What the director read when it chose an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Inputs {
    /// The weakness of the realm against all realms, ‰ (smoothed).
    pub weakness: i64,
    /// The strength of the realm's group: its own, its friends' and its
    /// guild's (smoothed).
    pub group: i64,
}

/// One fact.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Fact {
    /// Its number.
    pub id: FactId,
    /// The realm it happened to.
    pub subject: PlayerId,
    /// Who did it.
    pub actor: Actor,
    /// What kind.
    pub kind: Kind,
    /// Signed weight before the traits of the reader.
    pub weight: i64,
    /// Where; none for the realm as a whole.
    pub place: Option<Place>,
    /// When, in game time.
    pub time: GameMs,
    /// Why.
    pub cause: Cause,
    /// A major event of the director.
    #[serde(default)]
    pub major: bool,
    /// Hidden from the realm until found out (intrigue).
    #[serde(default)]
    pub secret: bool,
    /// The German sentence of the fact.
    pub note: String,
    /// What the director read, for its events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Inputs>,
}

/// A fact before it has a number.
#[derive(Clone, Debug)]
pub struct Draft {
    /// The realm it happened to.
    pub subject: PlayerId,
    /// Who did it.
    pub actor: Actor,
    /// What kind.
    pub kind: Kind,
    /// Signed weight.
    pub weight: i64,
    /// Where.
    pub place: Option<Place>,
    /// Why.
    pub cause: Cause,
    /// The German sentence.
    pub note: String,
}

/// The ledger of a round and the state of the director.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ledger {
    /// The seed of the director: one per round.
    #[serde(default)]
    pub seed: u64,
    /// The number of the next fact.
    #[serde(default)]
    pub next: u64,
    /// The facts of each realm, oldest first.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub facts: BTreeMap<PlayerId, Vec<Fact>>,
    /// The next game day the director judges.
    #[serde(default)]
    pub day: i64,
    /// Until when a realm rests after a bad event.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rest: BTreeMap<PlayerId, GameMs>,
    /// The strength of each realm, smoothed over the days.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub smooth: BTreeMap<PlayerId, i64>,
}

impl Ledger {
    /// Writes a fact at `time`. A realm keeps `ledger.facts_per_subject`
    /// facts: over the cap the lightest goes, the oldest first, so a heavy
    /// betrayal is not pushed out by many small gifts.
    pub fn record(&mut self, settings: &Settings, time: GameMs, draft: Draft) -> FactId {
        let id = FactId(self.next);
        self.next = self.next.saturating_add(1);
        let cause = match draft.cause {
            // A cause must be older than its consequence.
            Cause::Fact(older) if older >= id => Cause::Act(draft.subject),
            other => other,
        };
        let limit = usize::try_from(settings.value(Param::LedgerFactsPerSubject, time)).unwrap_or(1);
        let list = self.facts.entry(draft.subject).or_default();
        list.push(Fact {
            id,
            subject: draft.subject,
            actor: draft.actor,
            kind: draft.kind,
            weight: draft.weight,
            place: draft.place,
            time,
            cause,
            major: false,
            secret: false,
            note: draft.note,
            inputs: None,
        });
        while list.len() > limit.max(1) {
            // The newest fact stays: the cap forgets history, not the news. A
            // fact that a kept fact cites as its cause goes last, so „Warum?“
            // keeps its chain while anything else can go.
            let kept = &list[..list.len() - 1];
            let cited = |fact: &Fact| list.iter().any(|other| other.cause == Cause::Fact(fact.id));
            let weakest = |candidates: Vec<(usize, &Fact)>| {
                candidates
                    .into_iter()
                    .min_by_key(|(_, fact)| (fact.weight.unsigned_abs(), fact.time, fact.id))
                    .map(|(index, _)| index)
            };
            let free: Vec<(usize, &Fact)> = kept.iter().enumerate().filter(|(_, fact)| !cited(fact)).collect();
            let lightest = weakest(free).or_else(|| weakest(kept.iter().enumerate().collect()));
            match lightest {
                Some(index) => {
                    list.remove(index);
                }
                None => break,
            }
        }
        id
    }

    /// The fact `id` of `subject`.
    #[must_use]
    pub fn find(&self, subject: PlayerId, id: FactId) -> Option<&Fact> {
        self.facts.get(&subject)?.iter().find(|fact| fact.id == id)
    }

    /// The mutable fact `id` of `subject`.
    pub fn get_mut(&mut self, subject: PlayerId, id: FactId) -> Option<&mut Fact> {
        self.facts.get_mut(&subject)?.iter_mut().find(|fact| fact.id == id)
    }

    /// The facts `viewer` may read about its own realm, newest first: a
    /// secret fact stays hidden until it is found out.
    #[must_use]
    pub fn visible(&self, viewer: PlayerId) -> Vec<&Fact> {
        self.facts
            .get(&viewer)
            .into_iter()
            .flatten()
            .rev()
            .filter(|fact| !fact.secret)
            .collect()
    }

    /// The chain of `id` for `viewer`: the fact, then each cause fact. It
    /// ends at the first cause that is no fact, or (`broken`) at a cause the
    /// viewer cannot see: forgotten by the cap, or secret.
    #[must_use]
    pub fn chain(&self, viewer: PlayerId, id: FactId) -> Chain<'_> {
        let mut steps = Vec::new();
        let mut next = Some(id);
        while let Some(current) = next.take() {
            let Some(fact) = self.find(viewer, current).filter(|fact| !fact.secret) else {
                return Chain { steps, broken: true };
            };
            steps.push(fact);
            if let Cause::Fact(older) = fact.cause {
                next = Some(older);
            }
        }
        Chain { steps, broken: false }
    }
}

/// The chain of causes of a fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain<'a> {
    /// The fact first, then its causes.
    pub steps: Vec<&'a Fact>,
    /// The chain ends in a fact that is gone or hidden.
    pub broken: bool,
}

/// Writes the fact of a law enacted by `player` and, when the law moved the
/// mood, its consequence (the rule `law-mood`): the consequence's cause is
/// the law fact.
pub fn note_law(
    world: &mut crate::world::World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    statute: &crate::politics::laws::Law,
    option: usize,
    mood: i64,
) {
    let place = world.players.get(&player).and_then(|realm| realm.capital);
    let name = world
        .players
        .get(&player)
        .map_or_else(String::new, |realm| realm.name.clone());
    let choice = statute.options().get(option).copied().unwrap_or_default();
    let law_fact = world.ledger.record(
        settings,
        moment,
        Draft {
            subject: player,
            actor: Actor::Player(player),
            kind: Kind::Law,
            weight: 0,
            place,
            cause: Cause::Law(statute.code().to_owned()),
            note: format!("{name} setzt „{}“ auf „{choice}“", statute.label()),
        },
    );
    if mood != 0 {
        world.ledger.record(
            settings,
            moment,
            Draft {
                subject: player,
                actor: Actor::Player(player),
                kind: Kind::Mood,
                weight: mood,
                place,
                cause: Cause::Fact(law_fact),
                note: format!("Die Stimmung folgt dem Gesetz „{}“", statute.label()),
            },
        );
    }
}

/// Writes the fact of a building put up by `player`.
pub fn note_build(
    world: &mut crate::world::World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    label: &str,
    level: i64,
) {
    let place = world.players.get(&player).and_then(|realm| realm.capital);
    world.ledger.record(
        settings,
        moment,
        Draft {
            subject: player,
            actor: Actor::Player(player),
            kind: Kind::Build,
            weight: 0,
            place,
            cause: Cause::Act(player),
            note: format!("{label} gebaut, Stufe {level}"),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEA: PlayerId = PlayerId(1);
    const TOM: PlayerId = PlayerId(2);

    fn draft(subject: PlayerId, weight: i64, cause: Cause) -> Draft {
        Draft {
            subject,
            actor: Actor::Player(subject),
            kind: Kind::Mood,
            weight,
            place: None,
            cause,
            note: String::new(),
        }
    }

    fn capped(cap: i64) -> Settings {
        let mut settings = Settings::defaults();
        settings
            .change(Param::LedgerFactsPerSubject, cap, GameMs(0), false)
            .unwrap();
        settings
    }

    #[test]
    fn numbers_rise_and_facts_belong_to_their_subject() {
        let settings = Settings::defaults();
        let mut ledger = Ledger::default();
        let first = ledger.record(&settings, GameMs(5), draft(LEA, 1, Cause::Act(LEA)));
        let second = ledger.record(&settings, GameMs(6), draft(TOM, 1, Cause::Act(TOM)));
        assert_eq!((first, second), (FactId(0), FactId(1)));
        assert_eq!(ledger.visible(LEA).len(), 1);
        assert_eq!(ledger.visible(TOM)[0].id, second);
        assert!(
            ledger.find(LEA, second).is_none(),
            "a fact is found only in its subject"
        );
    }

    #[test]
    fn a_cause_must_be_older_than_its_consequence() {
        let settings = Settings::defaults();
        let mut ledger = Ledger::default();
        let id = ledger.record(&settings, GameMs(0), draft(LEA, 1, Cause::Fact(FactId(7))));
        assert_eq!(ledger.find(LEA, id).unwrap().cause, Cause::Act(LEA));
        let own = ledger.record(&settings, GameMs(0), draft(LEA, 1, Cause::Fact(FactId(1))));
        assert_eq!(ledger.find(LEA, own).unwrap().cause, Cause::Act(LEA));
        let later = ledger.record(&settings, GameMs(0), draft(LEA, 1, Cause::Fact(id)));
        assert_eq!(ledger.find(LEA, later).unwrap().cause, Cause::Fact(id));
    }

    #[test]
    fn over_the_cap_the_lightest_and_oldest_goes_and_the_newest_stays() {
        let settings = capped(3);
        let mut ledger = Ledger::default();
        let betrayal = ledger.record(&settings, GameMs(1), draft(LEA, -90, Cause::Act(LEA)));
        let old_gift = ledger.record(&settings, GameMs(2), draft(LEA, 1, Cause::Act(LEA)));
        let new_gift = ledger.record(&settings, GameMs(3), draft(LEA, 1, Cause::Act(LEA)));
        let newest = ledger.record(&settings, GameMs(4), draft(LEA, 1, Cause::Act(LEA)));
        let kept: Vec<FactId> = ledger.facts[&LEA].iter().map(|fact| fact.id).collect();
        assert_eq!(kept, [betrayal, new_gift, newest]);
        assert!(ledger.find(LEA, old_gift).is_none());
        // Spamming small facts never pushes the heavy one out.
        for tick in 5..40 {
            ledger.record(&settings, GameMs(tick), draft(LEA, 1, Cause::Act(LEA)));
        }
        assert_eq!(ledger.facts[&LEA].len(), 3);
        assert!(ledger.find(LEA, betrayal).is_some());
    }

    #[test]
    fn a_single_slot_cap_keeps_the_newest() {
        let settings = capped(1);
        let mut ledger = Ledger::default();
        ledger.record(&settings, GameMs(1), draft(LEA, -90, Cause::Act(LEA)));
        let newest = ledger.record(&settings, GameMs(2), draft(LEA, 1, Cause::Act(LEA)));
        assert_eq!(ledger.facts[&LEA].len(), 1);
        assert_eq!(ledger.facts[&LEA][0].id, newest);
    }

    #[test]
    fn the_chain_walks_to_the_origin() {
        let settings = Settings::defaults();
        let mut ledger = Ledger::default();
        let law = ledger.record(&settings, GameMs(0), draft(LEA, 0, Cause::Law("steuer".to_owned())));
        let mood = ledger.record(&settings, GameMs(0), draft(LEA, -4, Cause::Fact(law)));
        let chain = ledger.chain(LEA, mood);
        assert!(!chain.broken);
        assert_eq!(chain.steps.iter().map(|fact| fact.id).collect::<Vec<_>>(), [mood, law]);
        assert_eq!(chain.steps[1].cause.handle(), "law:steuer");
        assert_eq!(ledger.chain(LEA, law).steps.len(), 1);
    }

    #[test]
    fn the_chain_breaks_at_a_forgotten_or_secret_fact_and_never_crosses_realms() {
        let settings = capped(2);
        let mut ledger = Ledger::default();
        let root = ledger.record(&settings, GameMs(0), draft(LEA, 0, Cause::Act(LEA)));
        let middle = ledger.record(&settings, GameMs(1), draft(LEA, -9, Cause::Fact(root)));
        let end = ledger.record(&settings, GameMs(2), draft(LEA, -9, Cause::Fact(middle)));
        assert!(ledger.find(LEA, root).is_none(), "the cap forgot the root");
        let chain = ledger.chain(LEA, end);
        assert!(chain.broken);
        assert_eq!(chain.steps.len(), 2);
        ledger.get_mut(LEA, middle).unwrap().secret = true;
        let hidden = ledger.chain(LEA, end);
        assert!(hidden.broken);
        assert_eq!(hidden.steps.len(), 1);
        assert!(ledger.chain(LEA, middle).steps.is_empty(), "a secret fact has no chain");
        assert!(ledger.visible(LEA).iter().all(|fact| fact.id != middle));
        assert!(ledger.chain(TOM, end).steps.is_empty(), "another realm sees no chain");
    }

    #[test]
    fn handles_name_the_cause() {
        assert_eq!(Cause::Fact(FactId(3)).handle(), "fact:3");
        assert_eq!(Cause::Act(PlayerId(2)).handle(), "act:2");
        assert_eq!(Cause::Rule("x".to_owned()).handle(), "rule:x");
        assert_eq!(Kind::Crisis.code(), "crisis");
        assert_eq!(Kind::Law.code(), "law");
        assert_eq!(Kind::Build.code(), "build");
        assert_eq!(Kind::Mood.code(), "mood");
    }

    fn lea_world() -> (crate::world::World, Settings) {
        let mut world = crate::world::World::default();
        let settings = Settings::defaults();
        world
            .apply(
                &settings,
                GameMs(0),
                &crate::world::Command::Join { name: "Lea".to_owned() },
            )
            .unwrap();
        (world, settings)
    }

    #[test]
    fn a_law_writes_its_fact_and_the_mood_it_moves_as_a_consequence() {
        use crate::politics::{Law, Order};
        let (mut world, settings) = lea_world();
        world
            .apply(
                &settings,
                GameMs(0),
                &crate::world::Command::Politics {
                    player: LEA,
                    order: Order::Enact {
                        statute: Law::Taxes,
                        option: 2,
                    },
                },
            )
            .unwrap();
        let facts = &world.ledger.facts[&LEA];
        // The mine of the build test is not here: the law fact, then its consequence.
        let law = facts.iter().find(|fact| fact.kind == Kind::Law).unwrap();
        assert_eq!(law.cause, Cause::Law("steuer".to_owned()));
        assert_eq!(law.actor, Actor::Player(LEA));
        assert_eq!(law.note, "Lea setzt „Steuern“ auf „hoch“");
        assert_eq!(law.place, world.players[&LEA].capital);
        let mood = facts.iter().find(|fact| fact.kind == Kind::Mood).unwrap();
        assert_eq!(mood.cause, Cause::Fact(law.id));
        assert!(mood.weight < 0);
        assert_eq!(mood.note, "Die Stimmung folgt dem Gesetz „Steuern“");
    }

    #[test]
    fn a_law_without_mood_writes_no_consequence() {
        let (mut world, settings) = lea_world();
        note_law(
            &mut world,
            &settings,
            GameMs(0),
            LEA,
            &crate::politics::Law::Taxes,
            1,
            0,
        );
        let kinds: Vec<Kind> = world.ledger.facts[&LEA].iter().map(|fact| fact.kind).collect();
        assert_eq!(kinds, [Kind::Law]);
    }

    #[test]
    fn a_building_writes_its_fact() {
        let (mut world, settings) = lea_world();
        world
            .apply(
                &settings,
                GameMs(0),
                &crate::world::Command::Build {
                    player: LEA,
                    building: crate::economy::Building::Mine,
                },
            )
            .unwrap();
        let fact = &world.ledger.facts[&LEA][0];
        assert_eq!(fact.kind, Kind::Build);
        assert_eq!(fact.cause, Cause::Act(LEA));
        assert_eq!(fact.note, "Mine gebaut, Stufe 1");
        assert_eq!(fact.place, world.players[&LEA].capital);
    }

    #[test]
    fn a_cited_cause_outlives_free_facts_when_the_cap_bites() {
        let settings = capped(3);
        let mut ledger = Ledger::default();
        let root = ledger.record(&settings, GameMs(1), draft(LEA, 0, Cause::Act(LEA)));
        let child = ledger.record(&settings, GameMs(2), draft(LEA, -5, Cause::Fact(root)));
        let heavy = ledger.record(&settings, GameMs(3), draft(LEA, 50, Cause::Act(LEA)));
        let newest = ledger.record(&settings, GameMs(4), draft(LEA, 1, Cause::Act(LEA)));
        let kept: Vec<FactId> = ledger.facts[&LEA].iter().map(|fact| fact.id).collect();
        // The lightest free fact (child, weight 5) goes; root is cited by it, but child is itself gone: root is free next time.
        assert_eq!(kept.len(), 3);
        assert!(kept.contains(&heavy) && kept.contains(&newest));
        assert!(
            !kept.contains(&child) || kept.contains(&root),
            "a kept child keeps its cause"
        );
    }
}
