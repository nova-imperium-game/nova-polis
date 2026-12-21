//! The parts of the window `handel` for the trade after „Silk & Silver“
//! (ideas section 91): own markets and their exclusive rights, the
//! competitiveness of own routes, monopolies, trading posts, commissions and
//! expertise; and the line of `verwalt` that the supply comes first.

use polis_core::trade::firm::{self, Bent};
use polis_core::trade::hanse::{self, Effect, HanseCommand, HanseEvent};
use polis_core::trade::routes::{target_name, waits_for_supply};
use polis_core::trade::{Leg, Target, Terms};
use polis_core::{Good, Param, Place, PlayerId, SystemRef, World};

use super::universe::{Button, Line, Section, grouped};
use crate::game::Round;
use crate::game::notices::{in_label, left_label};

/// Grant an exclusive right (`data-a` = `g:s:good:player`).
pub const GRANT: &str = "recht";
/// Build a trading post (`data-a` = `g:s:effect`).
pub const POST: &str = "posten";
/// Offer a commission to the own capital (`data-a` = the good).
pub const OFFER: &str = "auftrag";
/// Take a commission (`data-a` = its number).
pub const TAKE: &str = "auftrag-annehmen";
/// Break a commission (`data-a` = its number).
pub const BREAK: &str = "auftrag-brechen";

/// Found the trading house or change its bent (`data-a` = the bent).
pub const BENT: &str = "ausrichtung";

/// The names of the actions of this part.
pub const ACTIONS: &[&str] = &[GRANT, POST, OFFER, TAKE, BREAK, BENT];

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

fn line(text: impl Into<String>, note: Option<String>, warn: bool, buttons: Vec<Button>) -> Line {
    Line {
        text: text.into(),
        note,
        warn,
        buttons,
    }
}

/// What a viewer sees of the Hanse.
pub struct Part<'view> {
    /// The world now.
    pub world: &'view World,
    /// The round.
    pub round: &'view Round,
    /// The viewer.
    pub seat: PlayerId,
    /// The viewer's capital.
    pub capital: Place,
}

impl Part<'_> {
    fn terms(&self) -> Terms<'_> {
        Terms::new(&self.round.settings, self.round.game_time())
    }

    fn left(&self, until: polis_core::GameMs) -> String {
        left_label(until.0 - self.round.game_time().0)
    }

    /// The foreign markets a route of the viewer sells in, with their goods.
    fn sold_into(&self) -> Vec<(SystemRef, Good)> {
        let mut found: Vec<(SystemRef, Good)> = self
            .world
            .trade
            .routes
            .values()
            .filter(|route| route.owner == self.seat)
            .filter_map(|route| match &route.target {
                Target::World(place)
                    if self.world.universe.planets.get(place).and_then(|planet| planet.owner) != Some(self.seat) =>
                {
                    Some((place.system_ref(), route.good))
                }
                _ => None,
            })
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The own markets: systems the viewer owns.
    fn own_markets(&self) -> Vec<SystemRef> {
        let mut found: Vec<SystemRef> = self
            .world
            .universe
            .worlds_of(self.seat)
            .map(|(place, _)| place.system_ref())
            .filter(|market| hanse::owner(self.world, *market) == Some(self.seat))
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    /// Competitiveness and share of the own routes (§91 K4).
    fn competition(&self, terms: &Terms<'_>) -> Vec<Line> {
        self.sold_into()
            .into_iter()
            .map(|(market, good)| {
                let mine = hanse::strength(self.world, terms, self.seat, market, good);
                let rivals: Vec<String> = hanse::sellers(self.world, market, good)
                    .into_iter()
                    .filter(|rival| *rival != self.seat)
                    .map(|rival| {
                        format!(
                            "{} {}",
                            self.round.name_of(rival),
                            super::trade::percent(hanse::market_share(self.world, terms, rival, market, good))
                        )
                    })
                    .collect();
                let own_share = super::trade::percent(hanse::market_share(self.world, terms, self.seat, market, good));
                let text = if rivals.is_empty() {
                    format!("{} in {market}: Anteil {own_share}, allein im Markt", good.label())
                } else {
                    format!(
                        "{} in {market}: Anteil {own_share} gegen {}",
                        good.label(),
                        rivals.join(", ")
                    )
                };
                let barred = !hanse::may_sell(self.world, terms, self.seat, market, good);
                let note = format!(
                    "Wettbewerbskraft {} = Expertise {} + Posten {} + Ansehen {}{}",
                    mine.total(),
                    mine.expertise,
                    mine.post,
                    mine.standing,
                    if barred {
                        " · gesperrt: Exklusivrecht eines anderen"
                    } else {
                        ""
                    }
                );
                line(text, Some(note), barred, Vec::new())
            })
            .collect()
    }

    /// Own markets: rights in force and the sellers who could get one.
    fn rights(&self, terms: &Terms<'_>) -> Vec<Line> {
        let mut lines = Vec::new();
        for market in self.own_markets() {
            for good in Good::ALL.iter().copied() {
                let sellers = hanse::sellers(self.world, market, good);
                match hanse::right(self.world, terms, market, good) {
                    Some(found) => {
                        lines.push(line(
                            format!(
                                "Exklusivrecht {} in {market}: {}, {}",
                                good.label(),
                                self.round.name_of(found.holder),
                                self.left(found.until)
                            ),
                            None,
                            false,
                            Vec::new(),
                        ));
                        for barred in sellers.iter().filter(|seller| **seller != found.holder) {
                            lines.push(line(
                                format!(
                                    "{} verkauft hier kein {} mehr (gesperrt: Exklusivrecht)",
                                    self.round.name_of(*barred),
                                    good.label()
                                ),
                                None,
                                false,
                                Vec::new(),
                            ));
                        }
                    }
                    None if !sellers.is_empty() => {
                        let names: Vec<String> = sellers.iter().map(|seller| self.round.name_of(*seller)).collect();
                        lines.push(line(
                            format!("{} in {market}: verkaufen {}", good.label(), names.join(", ")),
                            Some(format!(
                                "Ein Exklusivrecht gilt {} und sperrt alle anderen.",
                                self.left(polis_core::GameMs(
                                    self.round.game_time().0 + terms.value(Param::TradeRightMs)
                                ))
                            )),
                            false,
                            sellers
                                .iter()
                                .map(|seller| {
                                    button(
                                        format!("Exklusivrecht vergeben an {}", self.round.name_of(*seller)),
                                        GRANT,
                                        format!("{market}:{}:{}", good.code(), seller.0),
                                        true,
                                    )
                                })
                                .collect(),
                        ));
                    }
                    None => {}
                }
            }
        }
        lines
    }

    /// Monopolies the viewer holds and what they stir.
    fn monopolies(&self, terms: &Terms<'_>) -> Vec<Line> {
        Good::ALL
            .iter()
            .copied()
            .filter(|good| hanse::monopoly(self.world, terms, self.seat, *good))
            .map(|good| {
                let markets = hanse::held(self.world, terms, self.seat, good).len();
                let touched = hanse::touched(self.world, terms, self.seat, good).len();
                line(
                    format!("Dein Monopol auf {} in {markets} Märkten", good.label()),
                    Some(format!(
                        "Unruhe +{} auf {touched} fremden Welten",
                        terms.value(Param::TradeMonopolyUnrest)
                    )),
                    true,
                    Vec::new(),
                )
            })
            .collect()
    }

    /// Own posts and the markets a post could stand in, one of three.
    fn posts(&self, terms: &Terms<'_>) -> Vec<Line> {
        let full = polis_core::pricing::price(
            self.world,
            terms.settings(),
            terms.moment(),
            self.seat,
            Param::TradePostCostAdamant,
        );
        let stock = self
            .world
            .universe
            .planets
            .get(&self.capital)
            .map_or(0, |planet| planet.stock_of(Good::Adamant));
        let mut lines: Vec<Line> = self
            .world
            .trade
            .hanse
            .posts
            .iter()
            .filter(|found| found.owner == self.seat)
            .map(|found| {
                line(
                    format!("Handelsposten {}: {}", found.market, found.effect.label()),
                    None,
                    false,
                    Vec::new(),
                )
            })
            .collect();
        let mut markets: Vec<SystemRef> = self.sold_into().into_iter().map(|(market, _)| market).collect();
        markets.dedup();
        for market in markets {
            if hanse::post(self.world, self.seat, market).is_some() {
                continue;
            }
            let cost = hanse::post_cost(self.world, terms, self.seat, market);
            let cheaper = if cost < full {
                format!(" (Republik: statt {})", grouped(full))
            } else {
                String::new()
            };
            lines.push(line(
                format!("Handelsposten in {market}"),
                Some(format!(
                    "Kostet {} Adamant{cheaper} · eine Wirkung, für immer",
                    grouped(cost)
                )),
                false,
                Effect::ALL
                    .iter()
                    .copied()
                    .map(|effect| {
                        button(
                            format!("Handelsposten in {market}: {}", effect.label()),
                            POST,
                            format!("{market}:{}", effect.code()),
                            stock >= cost,
                        )
                    })
                    .collect(),
            ));
        }
        lines
    }

    /// Commissions: open ones of others, own running ones, own offers.
    fn commissions(&self, terms: &Terms<'_>) -> Vec<Line> {
        let mut lines = Vec::new();
        for (id, found) in &self.world.trade.hanse.commissions {
            let target = target_name(self.world, &Target::World(found.destination));
            match found.taken {
                None if found.issuer != self.seat => lines.push(line(
                    format!(
                        "Auftrag von {}: {} {} je Fahrt nach {target}",
                        self.round.name_of(found.issuer),
                        grouped(found.cargo),
                        found.good.label()
                    ),
                    Some(format!(
                        "Vorschuss {} Adamant · läuft {} · kein Zoll · Bruch kostet den Vorschuss und Ansehen",
                        grouped(found.advance),
                        self.left(polis_core::GameMs(
                            self.round.game_time().0 + terms.value(Param::TradeCommissionMs)
                        ))
                    )),
                    false,
                    vec![button(
                        format!("Auftrag annehmen: {target}"),
                        TAKE,
                        id.to_string(),
                        true,
                    )],
                )),
                None => lines.push(line(
                    format!(
                        "Dein Auftrag: {} {} nach {target}",
                        grouped(found.cargo),
                        found.good.label()
                    ),
                    Some("Noch niemand hat ihn angenommen.".to_owned()),
                    false,
                    Vec::new(),
                )),
                Some((taker, _)) if taker == self.seat && hanse::running(found, terms) => lines.push(line(
                    format!(
                        "Auftrag nach {target}: Vorschuss {} Adamant erhalten",
                        grouped(found.advance)
                    ),
                    Some(format!("Auftrag läuft {}", self.left(found.until))),
                    false,
                    vec![button("Auftrag brechen", BREAK, id.to_string(), true)],
                )),
                Some((taker, _)) if found.issuer == self.seat && hanse::running(found, terms) => {
                    lines.push(line(
                        format!("Dein Auftrag nach {target}: {} liefert", self.round.name_of(taker)),
                        Some(format!("läuft {}", self.left(found.until))),
                        false,
                        Vec::new(),
                    ));
                }
                Some(_) => {}
            }
        }
        let broken = self.world.trade.hanse.breaches.get(&self.seat).copied().unwrap_or(0);
        if broken > 0 {
            lines.push(line(
                format!("Vertragsbruch vermerkt: {broken}"),
                Some(format!(
                    "Jeder Bruch kostet {} Ansehen in jedem Markt.",
                    terms.value(Param::TradeStandingBreach)
                )),
                true,
                Vec::new(),
            ));
        }
        let good = Good::RAW
            .iter()
            .copied()
            .min_by_key(|good| {
                self.world
                    .universe
                    .planets
                    .get(&self.capital)
                    .map_or(0, |planet| planet.stock_of(*good))
            })
            .unwrap_or(Good::Adamant);
        lines.push(line(
            format!(
                "Auftrag ausschreiben: {} nach {}",
                good.label(),
                target_name(self.world, &Target::World(self.capital))
            ),
            Some("Ein anderes Reich liefert für eine feste Zeit, du zahlst im Voraus.".to_owned()),
            false,
            vec![button("Auftrag ausschreiben", OFFER, good.code(), true)],
        ));
        lines
    }

    /// The expertise of the realm.
    fn expertise(&self) -> Vec<Line> {
        Good::ALL
            .iter()
            .copied()
            .filter_map(|good| {
                let level = hanse::expertise(self.world, self.seat, good);
                (level > 0).then(|| {
                    line(
                        format!("Expertise {} {level} (bleibt beim Reich)", good.label()),
                        Some("Wächst mit jedem Verkauf in fremde Märkte.".to_owned()),
                        false,
                        Vec::new(),
                    )
                })
            })
            .collect()
    }

    /// The sections of the Hanse for the window `handel`.
    #[must_use]
    pub fn sections(&self) -> Vec<Section> {
        let terms = self.terms();
        let mut found = Vec::new();
        let mut push = |heading: &str, lines: Vec<Line>| {
            if !lines.is_empty() {
                found.push(Section {
                    heading: heading.to_owned(),
                    lines,
                });
            }
        };
        push("WETTBEWERB IN FREMDEN MÄRKTEN", self.competition(&terms));
        push("RECHTE IN DEINEN MÄRKTEN", self.rights(&terms));
        push("MONOPOLE", self.monopolies(&terms));
        push("HANDELSPOSTEN", self.posts(&terms));
        push("AUFTRÄGE", self.commissions(&terms));
        push("EXPERTISE", self.expertise());
        found
    }

    /// The window `handelshaus`: the bent of the trading house, one of
    /// three, and when it may change.
    #[must_use]
    pub fn firm(&self) -> Vec<Section> {
        let terms = self.terms();
        let current = firm::firm(self.world, self.seat);
        let (head, open) = if let Some(found) = current {
            let left = firm::free_at(&terms, found).0 - terms.moment().0;
            let when = if left > 0 { in_label(left) } else { "jetzt".to_owned() };
            let shown = line(
                format!("Ausrichtung {}, wechselbar {when}", found.bent.label()),
                Some(found.bent.text().to_owned()),
                false,
                Vec::new(),
            );
            (shown, left <= 0)
        } else {
            let shown = line(
                "Dein Reich hat kein Handelshaus",
                Some(format!(
                    "Gründung {} Adamant; danach ist die Ausrichtung gesperrt für {}",
                    grouped(terms.value(Param::TradeFirmCostAdamant)),
                    crate::game::notices::span_label(terms.value(Param::TradeFirmLockMs))
                )),
                false,
                Vec::new(),
            );
            (shown, true)
        };
        let choices = Bent::ALL
            .iter()
            .map(|bent| {
                let enabled = open && current.is_none_or(|found| found.bent != *bent);
                line(
                    bent.label(),
                    Some(bent.text().to_owned()),
                    false,
                    vec![button(bent.label(), BENT, bent.code(), enabled)],
                )
            })
            .collect();
        vec![
            Section {
                heading: "HANDELSHAUS".to_owned(),
                lines: vec![head],
            },
            Section {
                heading: "AUSRICHTUNG (EINE VON DREI)".to_owned(),
                lines: choices,
            },
        ]
    }

    /// The lines of `verwalt`: the supply comes first.
    #[must_use]
    pub fn supply_first(&self) -> Vec<Line> {
        let mut lines = vec![line(
            "Versorgung geht vor Gewinn",
            Some("Eine Route in einen fremden Markt lädt nur, was über dem Mindestbestand liegt.".to_owned()),
            false,
            Vec::new(),
        )];
        for route in self.world.trade.routes.values() {
            let empty = matches!(route.stage, Leg::Outbound { cargo, .. } if cargo < route.load);
            if route.owner == self.seat && empty && waits_for_supply(self.world, route) {
                lines.push(line(
                    format!("{} wartet: Ware geht in die Versorgung", route.name),
                    None,
                    true,
                    Vec::new(),
                ));
            }
        }
        lines
    }
}

/// The lines of the league for the window of a guild with the doctrine
/// Hanse: its cohesion, its parts and the shared rights; none for another
/// guild.
#[must_use]
pub fn league(world: &World, round: &Round, seat: PlayerId) -> Vec<Line> {
    let Some(id) = polis_core::trade::league::league_of(world, seat) else {
        return Vec::new();
    };
    let terms = Terms::new(&round.settings, round.game_time());
    let cohesion = polis_core::trade::league::cohesion(world, &terms, id);
    let most = terms.value(Param::TradeLeagueCohesionMax);
    let from = terms.value(Param::TradeLeagueShareCohesion);
    let shared = if cohesion.shared { cohesion.rights } else { 0 };
    let mut lines = vec![
        line(
            format!("Zusammenhalt {} von {most}", cohesion.value),
            Some(format!(
                "Exklusivrechte der Mitglieder {} · Märkte mit Unterbieten {}",
                cohesion.rights, cohesion.undercuts
            )),
            false,
            Vec::new(),
        ),
        line(
            format!("geteilte Exklusivrechte {shared}"),
            Some(format!(
                "Ab Zusammenhalt {from} teilen die Mitglieder ihre Exklusivrechte."
            )),
            false,
            Vec::new(),
        ),
    ];
    for (market, good) in polis_core::trade::league::undercut(world, id) {
        lines.push(line(
            format!("Mitglieder unterbieten sich: {} in {market}", good.label()),
            None,
            true,
            Vec::new(),
        ));
    }
    lines
}

/// The command of an action of this part.
///
/// # Errors
///
/// A text for an argument that does not fit.
pub fn command(
    name: &str,
    argument: &str,
    player: PlayerId,
    capital: Place,
    round: &Round,
) -> Result<HanseCommand, String> {
    let parts: Vec<&str> = argument.split(':').collect();
    let system = |galaxy: &str, number: &str| -> Result<SystemRef, String> {
        format!("{galaxy}:{number}")
            .parse::<SystemRef>()
            .map_err(|_| format!("Kein System: {argument}"))
    };
    let good = |code: &str| Good::from_code(code).ok_or_else(|| format!("Keine Ware: {code}"));
    Ok(match (name, parts.as_slice()) {
        (GRANT, [galaxy, number, code, holder]) => HanseCommand::Grant {
            player,
            market: system(galaxy, number)?,
            good: good(code)?,
            holder: PlayerId(holder.parse().map_err(|_| format!("Kein Reich: {holder}"))?),
        },
        (POST, [galaxy, number, effect]) => HanseCommand::BuildPost {
            player,
            market: system(galaxy, number)?,
            effect: Effect::from_code(effect).ok_or_else(|| format!("Keine Wirkung: {effect}"))?,
        },
        (OFFER, [code]) => HanseCommand::Offer {
            player,
            destination: capital,
            good: good(code)?,
            cargo: round.value(Param::TradeFreighterCapacity),
        },
        (TAKE, [id]) => HanseCommand::Take {
            player,
            commission: id.parse().map_err(|_| format!("Kein Auftrag: {id}"))?,
            from: capital,
        },
        (BREAK, [id]) => HanseCommand::Break {
            player,
            commission: id.parse().map_err(|_| format!("Kein Auftrag: {id}"))?,
        },
        (BENT, [code]) => HanseCommand::Choose {
            player,
            bent: Bent::from_code(code).ok_or_else(|| format!("Keine Ausrichtung: {code}"))?,
        },
        _ => return Err(format!("Unbekannte Handlung: {name}")),
    })
}

/// The German sentence of an event of the Hanse.
#[must_use]
pub fn describe(round: &Round, happened: &HanseEvent) -> String {
    let actor = round.name_of(happened.player());
    match happened {
        HanseEvent::Granted {
            market,
            good,
            holder,
            monopoly,
            ..
        } => format!(
            "{actor} gibt {} das Exklusivrecht auf {} in {market}{}",
            round.name_of(*holder),
            good.label(),
            if *monopoly { " – ein Monopol" } else { "" }
        ),
        HanseEvent::PostBuilt { market, effect, .. } => {
            format!("{actor} baut einen Handelsposten in {market}: {}", effect.label())
        }
        HanseEvent::Offered { commission, .. } => format!("{actor} schreibt den Auftrag {commission} aus"),
        HanseEvent::Taken {
            commission, advance, ..
        } => format!(
            "{actor} nimmt den Auftrag {commission} an, Vorschuss {} Adamant",
            grouped(*advance)
        ),
        HanseEvent::Broken { commission, .. } => format!("{actor} bricht den Auftrag {commission}"),
        HanseEvent::Chosen { bent, founded, .. } => {
            if *founded {
                format!("{actor} gründet ein Handelshaus: {}", bent.label())
            } else {
                format!("{actor} richtet das Handelshaus neu aus: {}", bent.label())
            }
        }
    }
}
