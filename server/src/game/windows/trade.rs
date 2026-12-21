//! The windows of trade (okf/features/trade-convoys-pirates.md): the Börse
//! (`boerse`), routes and markets (`handel`), one route (`route:<n>`), a
//! consumer without supply (`nachschub:<key>`) and what runs by itself
//! (`verwalt`); and the notices of trade for the band. The texts are German
//! and carry what the player needs for the decision; the frontend only draws
//! them (`server/resources/js/windows/Handel.tsx`).

use polis_core::trade::hanse;
use polis_core::trade::routes::{self, last_loss, route_risk, target_name, target_owner};
use polis_core::trade::{
    Errand, Leg, PERCENT, Route, Target, Terms, TradeCommand, consumer_store, exchange, share, supplied,
};
use polis_core::universe::PER_MILLE;
use polis_core::{Command, Good, Param, Place, PlayerId, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{Notice, NoticeAction, Sheet, left_label};

/// The window keys of trade.
pub const KEYS: &[&str] = &[
    "boerse",
    "handel",
    "verwalt",
    "handelshaus",
    "route:",
    "nachschub:",
    crate::game::map::SELECTION,
];

/// Exchange at the Kurs of the Hanse (`data-a` = `give:take:amount`).
pub const EXCHANGE: &str = "tauschen";
/// Take an offer (`data-a` = its number).
pub const ACCEPT: &str = "annehmen";
/// Put an offer up (`data-a` = `give:amount:take:amount`).
pub const POST: &str = "anbieten";
/// Withdraw an own offer (`data-a` = its number).
pub const WITHDRAW: &str = "zurueckziehen";
/// Draw a route from the capital (`data-a` = `place:good`).
pub const ROUTE: &str = "route";
/// Set the toll of an own market (`data-a` = `place:percent`).
pub const TOLL: &str = "zoll";
/// Build a freighter on the capital.
pub const FREIGHTER: &str = "frachter";
/// Switch the escort of a route (`data-a` = its number).
pub const ESCORT: &str = "geleit";
/// Switch the detour of a route.
pub const DETOUR: &str = "umlegen";
/// Switch the insurance of a route.
pub const INSURE: &str = "versichern";
/// Close a route.
pub const CLOSE: &str = "schliessen";
/// Call a flight back (`data-a` = its number).
pub const RECALL: &str = "zurueckrufen";
/// Raid a pirate nest from the map (`data-a` = the area's number).
pub const RAID: &str = "ausheben";
/// Lay a supply route to a consumer (`data-a` = its key).
pub const SUPPLY: &str = "versorgen";
/// Set a minimum stock (`data-a` = `good:amount`).
pub const MINIMUM: &str = "minimum";

pub(super) fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

pub(super) fn line(text: impl Into<String>, note: Option<String>) -> Line {
    Line {
        text: text.into(),
        note,
        ..Line::default()
    }
}

/// A share in ‰ as Germans read a percentage: „70 %“.
#[must_use]
pub fn percent(permille: i64) -> String {
    format!("{} %", permille.saturating_mul(PERCENT) / PER_MILLE)
}

pub(super) fn world_name(world: &World, place: Place) -> String {
    world
        .universe
        .planets
        .get(&place)
        .map_or_else(|| place.to_string(), |planet| planet.name.clone())
}

pub(super) fn stock(world: &World, place: Place, good: Good) -> i64 {
    world
        .universe
        .planets
        .get(&place)
        .map_or(0, |planet| planet.stock_of(good))
}

/// What a viewer sees of trade at the round's time.
struct Look<'view> {
    world: std::sync::Arc<World>,
    round: &'view Round,
    seat: PlayerId,
    capital: Place,
}

impl Look<'_> {
    fn terms(&self) -> Terms<'_> {
        Terms::new(&self.round.settings, self.round.game_time())
    }

    fn left(&self, until: polis_core::GameMs) -> String {
        left_label(until.0 - self.round.game_time().0)
    }

    fn owner_name(&self, owner: Option<PlayerId>) -> String {
        owner.map_or_else(|| "niemand".to_owned(), |seat| self.round.name_of(seat))
    }

    fn free(&self) -> i64 {
        self.world.trade.free_freighters(self.seat)
    }

    fn boerse(&self) -> Vec<Section> {
        let terms = self.terms();
        let kurs = Good::RAW
            .iter()
            .map(|good| {
                line(
                    format!(
                        "{}: Kurs {}",
                        good.label(),
                        percent(exchange::kurs(&self.world, &terms, *good))
                    ),
                    Some(format!(
                        "Grundwert {} Adamant je 1.000",
                        grouped(terms.worth_of(*good, PER_MILLE))
                    )),
                )
            })
            .collect();
        let hanse = self.hanse_lines(&terms);
        let (offers, mine) = self.offer_lines(&terms);
        let post = self.post_lines(&terms);
        let ledger = self.world.trade.ledger(self.seat);
        let stocks: Vec<String> = Good::RAW
            .iter()
            .map(|good| format!("{} {}", good.label(), grouped(stock(&self.world, self.capital, *good))))
            .collect();
        vec![
            Section {
                heading: "KURS DER HANSE".to_owned(),
                lines: kurs,
            },
            Section {
                heading: "TAUSCHEN BEI DER HANSE".to_owned(),
                lines: hanse,
            },
            Section {
                heading: "ANGEBOTE ANDERER".to_owned(),
                lines: offers,
            },
            Section {
                heading: "DEINE ANGEBOTE".to_owned(),
                lines: mine.into_iter().chain(post).collect(),
            },
            Section {
                heading: "DEIN BESTAND".to_owned(),
                lines: vec![
                    line(
                        format!(
                            "Bestand auf {}: {}",
                            world_name(&self.world, self.capital),
                            stocks.join(" · ")
                        ),
                        None,
                    ),
                    line(
                        format!("Frachtläufer: {} frei von {}", self.free(), ledger.freighters),
                        Some(format!(
                            "Ein Frachtläufer trägt {}.",
                            grouped(self.round.value(Param::TradeFreighterCapacity))
                        )),
                    ),
                ],
            },
        ]
    }

    fn route_state(&self, route: &Route) -> String {
        match route.stage {
            Leg::Outbound { arrives, cargo } => format!(
                "unterwegs mit {} {}, Ankunft {}",
                grouped(cargo),
                route.good.label(),
                self.left(arrives)
            ),
            Leg::Inbound { returns, .. } => format!("auf dem Rückweg, zurück {}", self.left(returns)),
        }
    }

    fn handel(&self) -> Vec<Section> {
        let terms = self.terms();
        let mine = self.route_lines();
        let draw = self.market_lines(&terms);
        let (default, highest) = (
            self.round.value(Param::TradeTollDefaultPercent),
            self.round.value(Param::TradeTollMaxPercent),
        );
        let tolls = self
            .world
            .universe
            .worlds_of(self.seat)
            .filter(|(place, _)| hanse::seat(&self.world, place.system_ref()) == Some(**place))
            .map(|(place, planet)| {
                let toll = self.world.trade.toll(&terms, *place);
                Line {
                    text: format!("Zoll auf {} (Markt {}): {toll} %", planet.name, place.system_ref()),
                    note: Some("Fremde Konvois zahlen ihn auf jeden Verkauf hier.".to_owned()),
                    warn: false,
                    buttons: [0, default, highest]
                        .into_iter()
                        .map(|choice| button(format!("{choice} %"), TOLL, format!("{place}:{choice}"), choice != toll))
                        .collect(),
                }
            })
            .collect();
        let ledger = self.world.trade.ledger(self.seat);
        let cost = self.round.value(Param::TradeFreighterCostAdamant);
        let mut sections = vec![
            Section {
                heading: "DEINE ROUTEN".to_owned(),
                lines: mine,
            },
            Section {
                heading: format!(
                    "NEUE ROUTE VON {}",
                    world_name(&self.world, self.capital).to_uppercase()
                ),
                lines: draw,
            },
            Section {
                heading: "ZOLL DEINER MÄRKTE".to_owned(),
                lines: tolls,
            },
            Section {
                heading: "FRACHTLÄUFER UND GELEIT".to_owned(),
                lines: vec![Line {
                    text: format!(
                        "{} Frachtläufer, {} frei · {} Geleitschiffe, {} frei",
                        ledger.freighters,
                        self.free(),
                        ledger.escorts,
                        self.world.trade.free_escorts(self.seat)
                    ),
                    note: Some(format!("Ein Frachtläufer kostet {} Adamant.", grouped(cost))),
                    warn: false,
                    buttons: vec![button(
                        "Frachtläufer bauen",
                        FREIGHTER,
                        "",
                        stock(&self.world, self.capital, Good::Adamant) >= cost,
                    )],
                }],
            },
        ];
        sections.extend(self.regard_section());
        sections.extend(self.hanse().sections());
        sections
    }

    /// How the realms that hold their hand over a pirate area, or that took
    /// a raid ill, regard the viewer („Ansehen bei Kaltmark: 50 von 100“).
    fn regard_section(&self) -> Option<Section> {
        let mut holders: std::collections::BTreeSet<PlayerId> =
            self.world.trade.areas.values().filter_map(|area| area.patron).collect();
        holders.extend(
            self.world
                .trade
                .regard
                .iter()
                .filter(|(_, about)| about.contains_key(&self.seat))
                .map(|(holder, _)| *holder),
        );
        holders.remove(&self.seat);
        let lines: Vec<Line> = holders
            .into_iter()
            .map(|holder| {
                let held = polis_core::trade::regard(
                    &self.world,
                    &self.round.settings,
                    self.round.game_time(),
                    holder,
                    self.seat,
                );
                line(
                    format!(
                        "Ansehen bei {}: {held} von {}",
                        self.round.name_of(holder),
                        polis_core::trade::raid::FULL
                    ),
                    None,
                )
            })
            .collect();
        (!lines.is_empty()).then(|| Section {
            heading: "ANSEHEN".to_owned(),
            lines,
        })
    }

    fn hanse(&self) -> super::hanse::Part<'_> {
        super::hanse::Part {
            world: &self.world,
            round: self.round,
            seat: self.seat,
            capital: self.capital,
        }
    }

    fn route(&self, id: u32, route: &Route) -> Vec<Section> {
        let owner = target_owner(&self.world, &route.target);
        let target = target_name(&self.world, &route.target);
        let mut about = vec![
            line(
                format!("Von {} nach {target}", world_name(&self.world, route.from)),
                Some(if owner == Some(self.seat) {
                    "Versorgung: die Ware kommt auf deinem Ziel an.".to_owned()
                } else {
                    format!("Markt von {}: die Ware wird dort verkauft.", self.owner_name(owner))
                }),
            ),
            line(
                format!(
                    "Ware {}, {} je Fahrt, {} Frachtläufer",
                    route.good.label(),
                    grouped(route.load),
                    route.freighters
                ),
                None,
            ),
        ];
        let next = match route.stage {
            Leg::Outbound { arrives, .. } => arrives,
            Leg::Inbound { returns, .. } => returns,
        };
        about.push(line(format!("Nächster Konvoi: {}", self.route_state(route)), None));
        let last = self.last_lines(route, owner, &target);
        let choices = self.choice_lines(id, route);
        vec![
            Section {
                heading: "DIE ROUTE".to_owned(),
                lines: about,
            },
            Section {
                heading: "LETZTE FAHRT".to_owned(),
                lines: last,
            },
            Section {
                heading: format!("DEINE WAHL BIS ZUM NÄCHSTEN KONVOI, {}", self.left(next).to_uppercase()),
                lines: choices,
            },
        ]
    }

    fn consumer(&self, consumer_key: &str) -> Option<Vec<Section>> {
        let consumer = self
            .world
            .trade
            .consumers
            .get(consumer_key)
            .filter(|found| found.owner == self.seat)?;
        let (left, lasts) = consumer_store(consumer, &self.round.settings, self.round.game_time());
        let tick = self.round.value(Param::ClockTickMs);
        let host = self
            .world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| {
                place.system_ref() == consumer.system && planet.owner.is_some_and(|owner| owner != self.seat)
            })
            .and_then(|(_, planet)| planet.owner)
            .map_or_else(String::new, |owner| format!(" bei {}", self.round.name_of(owner)));
        let markup = self.round.value(Param::TradeUnsuppliedFuelMarkupPercent);
        let source = self.cells_source();
        let supplied_now = supplied(&self.world, consumer_key);
        Some(vec![
            Section {
                heading: "WO ES STEHT".to_owned(),
                lines: vec![
                    line(
                        format!("{} steht im System {}{host}", consumer.name, consumer.system),
                        None,
                    ),
                    Line {
                        text: format!(
                            "Vorrat {} {}, reicht {}",
                            grouped(left),
                            Good::Cells.label(),
                            lasts.map_or_else(
                                || "ohne Ende".to_owned(),
                                |ticks| left_label(ticks.saturating_mul(tick))
                            )
                        ),
                        note: Some(format!(
                            "Verbrauch {} je Stunde",
                            grouped(consumer.need.saturating_mul(polis_core::trade::hour_ms() / tick.max(1)))
                        )),
                        warn: !supplied_now,
                        buttons: Vec::new(),
                    },
                ],
            },
            Section {
                heading: "FOLGE DER WAHL".to_owned(),
                lines: vec![
                    line(
                        format!(
                            "Ohne Nachschub: Treibstoff kostet vor Ort {markup} % mehr, oder es muss zum Auftanken pendeln"
                        ),
                        None,
                    ),
                    Line {
                        text: if supplied_now {
                            "Eine Versorgungsroute fliegt hierher: es bleibt versorgt.".to_owned()
                        } else {
                            match source {
                                Some((place, cells)) => format!(
                                    "Versorgungsroute von {} ({} {}): es bleibt versorgt",
                                    world_name(&self.world, place),
                                    grouped(cells),
                                    Good::Cells.label()
                                ),
                                None => format!("Keine Welt hat {} für eine Versorgungsroute.", Good::Cells.label()),
                            }
                        },
                        note: Some("Die Route fliegt immer wieder, bis du sie schließt.".to_owned()),
                        warn: false,
                        buttons: vec![button(
                            "Versorgungsroute legen",
                            SUPPLY,
                            consumer_key,
                            !supplied_now && source.is_some() && self.free() > 0,
                        )],
                    },
                ],
            },
        ])
    }

    /// The own world with the most fuel cells in the galaxy of the capital.
    fn cells_source(&self) -> Option<(Place, i64)> {
        cells_source(&self.world, self.seat)
    }

    fn verwalt(&self) -> Vec<Section> {
        let ledger = self.world.trade.ledger(self.seat);
        let running = self.running_lines();
        let steps = [
            self.round.value(Param::TradeMinimumLow),
            self.round.value(Param::TradeMinimumMid),
            self.round.value(Param::TradeMinimumHigh),
        ];
        let shrink = percent(self.round.value(Param::TradeAutoLossPermille));
        let minimum = Good::RAW
            .iter()
            .map(|good| {
                let chosen = ledger.minimum.get(good).copied().unwrap_or(0);
                let probe = if chosen > 0 { chosen } else { steps[0] };
                let mut worlds: Vec<(Place, i64)> = self
                    .world
                    .universe
                    .worlds_of(self.seat)
                    .map(|(place, planet)| (*place, planet.stock_of(*good)))
                    .collect();
                worlds.sort_by_key(|(place, amount)| (*amount, *place));
                let short = worlds.first().filter(|(_, amount)| *amount < probe);
                let rich = worlds.last().filter(|(_, amount)| *amount > probe);
                let note = match (short, rich) {
                    (Some((low, amount)), Some((high, _))) => format!(
                        "Bei {}: auf {} fehlen {}, kommt von {} · {shrink} Schwund",
                        grouped(probe),
                        world_name(&self.world, *low),
                        grouped(probe - amount),
                        world_name(&self.world, *high)
                    ),
                    _ => format!("Bei {} fehlt nirgends etwas · {shrink} Schwund", grouped(probe)),
                };
                Line {
                    text: format!(
                        "{}: Mindestbestand {}",
                        good.label(),
                        if chosen > 0 { grouped(chosen) } else { "aus".to_owned() }
                    ),
                    note: Some(note),
                    warn: short.is_some(),
                    buttons: steps
                        .iter()
                        .map(|step| {
                            button(
                                grouped(*step),
                                MINIMUM,
                                format!("{}:{step}", good.code()),
                                *step != chosen,
                            )
                        })
                        .chain(std::iter::once(button(
                            "Aus",
                            MINIMUM,
                            format!("{}:0", good.code()),
                            chosen > 0,
                        )))
                        .collect(),
                }
            })
            .collect();
        vec![
            Section {
                heading: "WAS GERADE VON SELBST GESCHIEHT".to_owned(),
                lines: running,
            },
            Section {
                heading: "VERSORGUNG ZUERST".to_owned(),
                lines: self.hanse().supply_first(),
            },
            Section {
                heading: "MINDESTBESTAND JE WELT".to_owned(),
                lines: minimum,
            },
            Section {
                heading: "WAS ES FREISCHALTET".to_owned(),
                lines: vec![line(
                    "Mit der Kogitator-Doktrin St. 5 kommt das Reichslager: der Überschuss jeder Welt fliegt zur Hauptwelt.",
                    None,
                )],
            },
        ]
    }
}

impl Look<'_> {
    fn hanse_lines(&self, terms: &Terms<'_>) -> Vec<Line> {
        let capacity = self.round.value(Param::TradeFreighterCapacity);
        let mut hanse = Vec::new();
        for give in Good::RAW {
            for take in Good::RAW.iter().filter(|take| *take != give) {
                let comes = exchange::quote(&self.world, terms, *give, *take, capacity);
                let needed = terms.freighters_for(capacity.max(comes));
                let enabled = stock(&self.world, self.capital, *give) >= capacity && self.free() >= needed;
                hanse.push(Line {
                    text: format!(
                        "{} {} gegen {} {}",
                        grouped(capacity),
                        give.label(),
                        grouped(comes),
                        take.label()
                    ),
                    note: Some(format!(
                        "Frachter nötig: {needed} · Ankunft nach {} · Gebühr {}",
                        super::super::notices::span_label(self.round.value(Param::TradeExchangeTripMs)),
                        percent(self.round.value(Param::TradeExchangeFeePermille))
                    )),
                    warn: false,
                    buttons: vec![button(
                        "Tauschen",
                        EXCHANGE,
                        format!("{}:{}:{capacity}", give.code(), take.code()),
                        enabled,
                    )],
                });
            }
        }
        hanse
    }

    fn offer_lines(&self, terms: &Terms<'_>) -> (Vec<Line>, Vec<Line>) {
        let mut offers = Vec::new();
        let mut mine = Vec::new();
        for (id, offer) in &self.world.trade.offers {
            let what = format!(
                "{} {} für {} {}",
                grouped(offer.give_amount),
                offer.give.label(),
                grouped(offer.take_amount),
                offer.take.label()
            );
            if offer.owner == self.seat {
                mine.push(Line {
                    text: format!("Du gibst {what}"),
                    note: Some(format!("läuft {}", self.left(offer.expires))),
                    warn: false,
                    buttons: vec![button("Zurückziehen", WITHDRAW, id.to_string(), true)],
                });
                continue;
            }
            let needed = terms.freighters_for(offer.give_amount);
            let enabled = offer.world.galaxy == self.capital.galaxy
                && stock(&self.world, self.capital, offer.take) >= offer.take_amount
                && self.free() >= needed;
            offers.push(Line {
                text: format!("{} gibt {what}", self.round.name_of(offer.owner)),
                note: Some(format!(
                    "Frachter nötig: {needed} · von {} · läuft {}",
                    world_name(&self.world, offer.world),
                    self.left(offer.expires)
                )),
                warn: false,
                buttons: vec![button("Tauschen", ACCEPT, id.to_string(), enabled)],
            });
        }
        if offers.is_empty() {
            offers.push(line("Gerade bietet niemand etwas an.", None));
        }
        (offers, mine)
    }

    fn post_lines(&self, terms: &Terms<'_>) -> Vec<Line> {
        let capacity = self.round.value(Param::TradeFreighterCapacity);
        let mut post = Vec::new();
        for (index, give) in Good::RAW.iter().enumerate() {
            let take = Good::RAW[(index + 1) % Good::RAW.len()];
            let wanted = terms.worth_of(*give, capacity).saturating_mul(PER_MILLE) / terms.worth(take).max(1);
            post.push(Line {
                text: format!(
                    "{} {} für {} {}",
                    grouped(capacity),
                    give.label(),
                    grouped(wanted),
                    take.label()
                ),
                note: Some("Die Ware liegt bis zum Tausch beiseite.".to_owned()),
                warn: false,
                buttons: vec![button(
                    "Angebot einstellen",
                    POST,
                    format!("{}:{capacity}:{}:{wanted}", give.code(), take.code()),
                    stock(&self.world, self.capital, *give) >= capacity,
                )],
            });
        }
        post
    }

    fn route_lines(&self) -> Vec<Line> {
        let mut mine: Vec<Line> = self
            .world
            .trade
            .routes
            .iter()
            .filter(|(_, route)| route.owner == self.seat)
            .map(|(id, route)| Line {
                text: format!(
                    "{}: {} nach {}, {}",
                    route.name,
                    world_name(&self.world, route.from),
                    target_name(&self.world, &route.target),
                    route.good.label()
                ),
                note: Some(match last_loss(route) {
                    Some(lost) if lost > 0 => format!(
                        "{} · letzte Fahrt {} geplündert",
                        self.route_state(route),
                        percent(lost)
                    ),
                    _ => self.route_state(route),
                }),
                warn: last_loss(route).is_some_and(|lost| lost > 0),
                buttons: vec![button("Öffnen", "open", format!("route:{id}"), true)],
            })
            .collect();
        if mine.is_empty() {
            mine.push(line("Noch keine Route.", None));
        }
        mine
    }

    fn market_lines(&self, terms: &Terms<'_>) -> Vec<Line> {
        let cargo = self
            .round
            .value(Param::TradeFreighterCapacity)
            .saturating_mul(self.round.value(Param::TradeRouteDefaultLoads));
        let good = Good::RAW
            .iter()
            .copied()
            .max_by_key(|good| stock(&self.world, self.capital, *good))
            .unwrap_or(Good::Adamant);
        let mut markets: Vec<(i64, Place)> = self
            .world
            .universe
            .planets
            .iter()
            .filter(|(place, planet)| {
                place.galaxy == self.capital.galaxy && planet.owner.is_some() && **place != self.capital
            })
            // one row per foreign market (§91 K1), one per own world for supply
            .filter(|(place, planet)| {
                planet.owner == Some(self.seat) || hanse::seat(&self.world, place.system_ref()) == Some(**place)
            })
            .filter_map(|(place, _)| {
                Some((
                    polis_core::trade::distance(&self.world, self.capital.system_ref(), place.system_ref())?,
                    *place,
                ))
            })
            .collect();
        markets.sort();
        let rows = usize::try_from(self.round.value(Param::TradeMarketRows)).unwrap_or(usize::MAX);
        let needed = polis_core::trade::firm::freighters_for(&self.world, terms, self.seat, cargo);
        let mut draw = Vec::new();
        for (_, place) in markets.into_iter().take(rows) {
            let target = Target::World(place);
            let owner = target_owner(&self.world, &target);
            let probe = Route {
                owner: self.seat,
                name: String::new(),
                from: self.capital,
                target: target.clone(),
                good,
                load: cargo,
                freighters: needed,
                escorted: false,
                detour: false,
                insured: false,
                stage: Leg::Outbound {
                    arrives: terms.moment(),
                    cargo,
                },
                last: None,
            };
            let (danger, area) = route_risk(&self.world, terms, &probe);
            let per_day = routes::expected_per_day(&self.world, terms, &probe, cargo);
            let foreign = owner != Some(self.seat);
            let risk = match area.and_then(|id| self.world.trade.areas.get(&id)) {
                Some(found) => format!("Risiko {}: {}", percent(danger), found.name),
                None => "Risiko 0 %: kein Piratengebiet am Weg".to_owned(),
            };
            draw.push(Line {
                text: if foreign {
                    format!(
                        "Markt {} · Zoll {} % · {} ({}) · Ware {}",
                        place.system_ref(),
                        self.world.trade.toll(terms, place),
                        world_name(&self.world, place),
                        self.owner_name(owner),
                        good.label()
                    )
                } else {
                    format!(
                        "Versorgung nach {} · Ware {}",
                        world_name(&self.world, place),
                        good.label()
                    )
                },
                note: Some(format!(
                    "bringt etwa +{} Adamant je Tag · {risk} · Frachter nötig: {needed}{}",
                    grouped(per_day),
                    republic_note(&self.world, terms, self.capital, foreign)
                )),
                warn: danger > 0,
                buttons: vec![button(
                    "Route ziehen",
                    ROUTE,
                    format!("{place}:{}", good.code()),
                    self.free() >= needed,
                )],
            });
        }
        if draw.is_empty() {
            draw.push(line("Kein Markt in deiner Galaxie bekannt.", None));
        }
        draw
    }

    fn last_lines(&self, route: &Route, owner: Option<PlayerId>, target: &str) -> Vec<Line> {
        let mut last = Vec::new();
        let loss = last_loss(route).unwrap_or(0);
        if let Some(trip) = &route.last {
            last.push(Line {
                text: format!(
                    "Verlust heute {}: {} von {} {} geplündert",
                    percent(loss),
                    grouped(trip.lost),
                    grouped(trip.cargo),
                    route.good.label()
                ),
                note: Some(format!(
                    "Angekommen {} · Erlös {} Adamant · Zoll {} · Versicherung {}",
                    grouped(trip.delivered),
                    grouped(trip.earned),
                    grouped(trip.toll),
                    grouped(trip.payout)
                )),
                warn: trip.lost > 0,
                buttons: Vec::new(),
            });
            if let Some(found) = trip.area.and_then(|area| self.world.trade.areas.get(&area)) {
                last.push(line(
                    format!("Wer plündert: {}", found.name),
                    Some(match found.patron {
                        Some(patron) => format!(
                            "{} hält die Hand darüber und bekommt einen Teil der Beute.",
                            self.round.name_of(patron)
                        ),
                        None => "Piraten ohne Schutzherrn.".to_owned(),
                    }),
                ));
            }
            if let Some(privateer) = trip.privateer {
                last.push(Line {
                    text: format!(
                        "Kaperbrief von {}: {} {} genommen",
                        self.round.name_of(privateer),
                        grouped(trip.seized),
                        route.good.label()
                    ),
                    note: Some("Das ist eine Tat dieses Reichs, nicht der Piraten.".to_owned()),
                    warn: true,
                    buttons: Vec::new(),
                });
            }
            if trip.lost > 0
                && owner == Some(self.seat)
                && let Some(estate) = route.good.wanted_by()
            {
                last.push(Line {
                    text: format!(
                        "Folge: die {} auf {target} bekommen zu wenig {}",
                        estate.label(),
                        route.good.label()
                    ),
                    note: Some(format!("Es kommen nur {} an.", grouped(trip.delivered))),
                    warn: true,
                    buttons: Vec::new(),
                });
            }
        } else {
            last.push(line("Noch keine Fahrt angekommen.", None));
        }
        last
    }

    fn choice_lines(&self, id: u32, route: &Route) -> Vec<Line> {
        let terms = self.terms();
        let (now_risk, _) = route_risk(&self.world, &terms, route);
        let mut escorted = route.clone();
        escorted.escorted = true;
        escorted.detour = false;
        let (with_escort, _) = route_risk(&self.world, &terms, &escorted);
        let free_escorts = self.world.trade.free_escorts(self.seat);
        let detour = self.round.value(Param::TradeDetourPermille);
        let premium = routes::premium(&self.world, &terms, route, route.load);
        vec![
            Line {
                text: if route.escorted {
                    format!("Ein Geleitschiff fliegt mit: Verlust {}", percent(now_risk))
                } else {
                    format!(
                        "Geleit: Verlust sinkt von {} auf {}, es kommen {} an",
                        percent(now_risk),
                        percent(with_escort),
                        percent(PER_MILLE - with_escort)
                    )
                },
                note: Some(format!("Geleitschiffe frei: {free_escorts}")),
                warn: false,
                buttons: vec![if route.escorted {
                    button("Geleit abziehen", ESCORT, id.to_string(), true)
                } else {
                    button("Geleit stellen", ESCORT, id.to_string(), free_escorts > 0)
                }],
            },
            Line {
                text: if route.detour {
                    "Die Route fliegt um die Piratengebiete herum.".to_owned()
                } else {
                    format!(
                        "Route umlegen: Weg {} so lang, kein Piratengebiet, es kommen 100 % an",
                        percent(detour)
                    )
                },
                note: Some("Der längere Weg heißt weniger Fahrten je Tag.".to_owned()),
                warn: false,
                buttons: vec![button(
                    if route.detour {
                        "Gerade fliegen"
                    } else {
                        "Route umlegen"
                    },
                    DETOUR,
                    id.to_string(),
                    true,
                )],
            },
            Line {
                text: if route.insured {
                    "Die Hanse versichert die Route.".to_owned()
                } else {
                    format!(
                        "Versichern: Prämie etwa {} Adamant je Fahrt, die Hanse zahlt {} des Verlusts",
                        grouped(premium),
                        percent(self.round.value(Param::TradeInsurancePayoutPermille))
                    )
                },
                note: None,
                warn: false,
                buttons: vec![button(
                    if route.insured {
                        "Versicherung kündigen"
                    } else {
                        "Versichern"
                    },
                    INSURE,
                    id.to_string(),
                    true,
                )],
            },
            Line {
                text: "Route schließen".to_owned(),
                note: Some("Die Frachtläufer sind sofort frei, die Ladung kommt zurück.".to_owned()),
                warn: false,
                buttons: vec![button("Schließen", CLOSE, id.to_string(), true)],
            },
        ]
    }

    fn running_lines(&self) -> Vec<Line> {
        let ledger = self.world.trade.ledger(self.seat);
        let mut running: Vec<Line> = self
            .world
            .trade
            .routes
            .values()
            .filter(|route| route.owner == self.seat)
            .map(|route| {
                line(
                    format!("{} fährt von selbst", route.name),
                    Some(self.route_state(route)),
                )
            })
            .collect();
        for (good, amount) in ledger.minimum.iter().filter(|(_, amount)| **amount > 0) {
            running.push(line(
                format!(
                    "Der Nachschub hält {} über {} auf jeder Welt",
                    good.label(),
                    grouped(*amount)
                ),
                None,
            ));
        }
        for flight in self
            .world
            .trade
            .flights
            .values()
            .filter(|flight| flight.owner == self.seat && flight.errand == Errand::Supply)
        {
            running.push(line(
                format!(
                    "{} {} kommt von {} nach {}",
                    grouped(flight.amount),
                    flight.good.label(),
                    world_name(&self.world, flight.from),
                    world_name(&self.world, flight.destination)
                ),
                Some(format!("Ankunft {}", self.left(flight.arrives))),
            ));
        }
        if running.is_empty() {
            running.push(line("Noch nichts: keine Route, kein Mindestbestand.", None));
        }
        running
    }
}

/// The own world with the most fuel cells.
fn cells_source(world: &World, player: PlayerId) -> Option<(Place, i64)> {
    world
        .universe
        .worlds_of(player)
        .map(|(place, planet)| (*place, planet.stock_of(Good::Cells)))
        .filter(|(_, cells)| *cells > 0)
        .max_by_key(|(place, cells)| (*cells, std::cmp::Reverse(*place)))
}

fn look(round: &Round, seat: PlayerId) -> Option<Look<'_>> {
    let world = round.world_now();
    let capital = world.players.get(&seat)?.capital?;
    Some(Look {
        world,
        round,
        seat,
        capital,
    })
}

/// What a window of trade shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let shown = look(viewer.round, viewer.seat)?;
    let (title, sections) = match window_key {
        "boerse" => ("Börse".to_owned(), shown.boerse()),
        "handel" => ("Handel und Routen".to_owned(), shown.handel()),
        "verwalt" => ("Reichsverwaltung".to_owned(), shown.verwalt()),
        "handelshaus" => ("Handelshaus".to_owned(), shown.hanse().firm()),
        key => {
            if let Some(number) = key.strip_prefix("route:") {
                let id: u32 = number.parse().ok()?;
                let route = shown
                    .world
                    .trade
                    .routes
                    .get(&id)
                    .filter(|route| route.owner == viewer.seat)?;
                (route.name.clone(), shown.route(id, route))
            } else {
                let consumer = key.strip_prefix("nachschub:")?;
                let name = shown.world.trade.consumers.get(consumer)?.name.clone();
                (format!("{name}: Nachschub"), shown.consumer(consumer)?)
            }
        }
    };
    Some(json!({ "title": title, "sections": sections }))
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("Keine Zahl: {text}"))
}

fn good(code: &str) -> Result<Good, String> {
    Good::from_code(code).ok_or_else(|| format!("Unbekannte Ware: {code}"))
}

/// The place and the rest of `place:rest` (a place has two colons).
fn place_and(text: &str) -> Result<(Place, &str), String> {
    let mut colons = text.match_indices(':').map(|(index, _)| index);
    let (Some(_), Some(_)) = (colons.next(), colons.next()) else {
        return Err(format!("Kein Ort: {text}"));
    };
    let (place, rest) = colons
        .next()
        .map_or((text, ""), |third| (&text[..third], &text[third + 1..]));
    let place: Place = place.parse().map_err(|_| format!("Kein Ort: {text}"))?;
    Ok((place, rest))
}

fn switch(world: &World, player: PlayerId, argument: &str, read: fn(&Route) -> bool) -> Result<(u32, bool), String> {
    let route: u32 = number(argument)?;
    let found = world
        .trade
        .routes
        .get(&route)
        .filter(|found| found.owner == player)
        .ok_or_else(|| "Diese Route gehört dir nicht".to_owned())?;
    Ok((route, !read(found)))
}

/// The switch of the escort, the detour or the insurance of a route.
fn switched(world: &World, player: PlayerId, name: &str, argument: &str) -> Result<TradeCommand, String> {
    Ok(match name {
        ESCORT => {
            let (route, active) = switch(world, player, argument, |route| route.escorted)?;
            TradeCommand::Escort { player, route, active }
        }
        DETOUR => {
            let (route, active) = switch(world, player, argument, |route| route.detour)?;
            TradeCommand::Detour { player, route, active }
        }
        _ => {
            let (route, active) = switch(world, player, argument, |route| route.insured)?;
            TradeCommand::Insure { player, route, active }
        }
    })
}

/// The command an action in a window of trade stands for.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    hanse_action(viewer, &action).or_else(|| trade_action(viewer, action))
}

fn trade_action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    // in the window of the map trade answers only what its marks offer
    if action.window == crate::game::map::SELECTION && ![ESCORT, DETOUR, RECALL, RAID].contains(&action.name) {
        return None;
    }
    let player = viewer.seat;
    let world = &viewer.round.world;
    let capital = world.players.get(&player).and_then(|seat| seat.capital);
    let argument = action.argument;
    let parts: Vec<&str> = argument.split(':').collect();
    let command = || -> Result<TradeCommand, String> {
        let capital = capital.ok_or_else(|| "Du hast keine Hauptwelt".to_owned())?;
        Ok(match (action.name, parts.as_slice()) {
            (EXCHANGE, [give, take, amount]) => TradeCommand::Exchange {
                player,
                world: capital,
                give: good(give)?,
                take: good(take)?,
                amount: number(amount)?,
            },
            (ACCEPT, _) => TradeCommand::Accept {
                player,
                offer: number(argument)?,
                world: capital,
            },
            (WITHDRAW, _) => TradeCommand::Withdraw {
                player,
                offer: number(argument)?,
            },
            (POST, [give, give_amount, take, take_amount]) => TradeCommand::Post {
                player,
                world: capital,
                give: good(give)?,
                give_amount: number(give_amount)?,
                take: good(take)?,
                take_amount: number(take_amount)?,
            },
            (ROUTE, _) => {
                let (place, code) = place_and(argument)?;
                let cargo = viewer
                    .round
                    .value(Param::TradeFreighterCapacity)
                    .saturating_mul(viewer.round.value(Param::TradeRouteDefaultLoads));
                TradeCommand::OpenRoute {
                    player,
                    from: capital,
                    target: Target::World(place),
                    good: good(code)?,
                    cargo,
                }
            }
            (TOLL, _) => {
                let (place, percent) = place_and(argument)?;
                TradeCommand::SetToll {
                    player,
                    world: place,
                    percent: number(percent)?,
                }
            }
            (FREIGHTER, _) => TradeCommand::BuildFreighter { player, world: capital },
            (ESCORT | DETOUR | INSURE, _) => switched(world, player, action.name, argument)?,
            (CLOSE, _) => TradeCommand::CloseRoute {
                player,
                route: number(argument)?,
            },
            (RAID, _) => TradeCommand::RaidNest {
                player,
                area: number(argument)?,
            },
            (RECALL, _) => TradeCommand::Recall {
                player,
                flight: number(argument)?,
            },
            (SUPPLY, _) => {
                let (source, _) =
                    cells_source(world, player).ok_or_else(|| format!("Keine Welt hat {}", Good::Cells.label()))?;
                TradeCommand::OpenRoute {
                    player,
                    from: source,
                    target: Target::Consumer(argument.to_owned()),
                    good: Good::Cells,
                    cargo: viewer.round.value(Param::TradeFreighterCapacity),
                }
            }
            (MINIMUM, [code, amount]) => TradeCommand::SetMinimum {
                player,
                good: good(code)?,
                amount: number(amount)?,
            },
            _ => return Err(format!("Unbekannte Handlung: {}", action.name)),
        })
    };
    Some(command().map(Command::Trade))
}

/// An action of the Hanse (§91), if it is one.
fn hanse_action(viewer: Viewer<'_>, action: &Action<'_>) -> Option<Result<Command, String>> {
    if !super::hanse::ACTIONS.contains(&action.name) {
        return None;
    }
    let player = viewer.seat;
    let Some(capital) = viewer.round.world.players.get(&player).and_then(|seat| seat.capital) else {
        return Some(Err("Du hast keine Hauptwelt".to_owned()));
    };
    Some(
        super::hanse::command(action.name, action.argument, player, capital, viewer.round)
            .map(|asked| Command::Trade(TradeCommand::Hanse(asked))),
    )
}

/// The German sentence of an event of the Hanse (§91).
#[must_use]
pub fn describe_hanse(round: &Round, happened: &polis_core::trade::hanse::HanseEvent) -> String {
    super::hanse::describe(round, happened)
}

/// The notices of trade: a route that is plundered, a flight on its way, a
/// consumer that runs out of fuel cells.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let Some(shown) = look(round, seat) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    plunder_notices(round, &shown, &mut found);
    flight_notices(round, &shown, &mut found);
    consumer_notices(round, &shown, &mut found);
    found
}

fn plunder_notices(round: &Round, shown: &Look<'_>, found: &mut Vec<Notice>) {
    let terms = shown.terms();
    let world = &shown.world;
    let seat = shown.seat;
    for (id, route) in world.trade.routes.iter().filter(|(_, route)| route.owner == seat) {
        let Some(trip) = route.last.as_ref().filter(|trip| trip.lost > 0 && !route.escorted) else {
            continue;
        };
        let (danger, area) = route_risk(world, &terms, route);
        if danger <= 0 {
            continue;
        }
        let patron = area
            .and_then(|area| world.trade.areas.get(&area))
            .and_then(|found| found.patron);
        let next = match route.stage {
            Leg::Outbound { arrives, .. } => arrives,
            Leg::Inbound { returns, .. } => returns,
        };
        found.push(Notice {
            key: format!("route:{id}:pluender"),
            sheet: Sheet::Needs,
            decision: true,
            urgent: false,
            title: match patron {
                Some(_) => format!("{} wird geplündert", route.name),
                None => format!(
                    "Piraten plündern {} nach {}",
                    route.good.label(),
                    target_name(world, &route.target)
                ),
            },
            stake: format!(
                "Sonst: wieder {} der Fracht verloren{}",
                percent(share(trip.lost, trip.cargo)),
                patron.map_or_else(String::new, |seat| format!(
                    ", {} bekommt die Beute",
                    round.name_of(seat)
                ))
            ),
            deadline: Some(next),
            happened: Some(trip.arrived),
            window: Some(format!("route:{id}")),
            category: Some("Handel".to_owned()),
            ..Notice::default()
        });
    }
}

fn flight_notices(round: &Round, shown: &Look<'_>, found: &mut Vec<Notice>) {
    let world = &shown.world;
    let seat = shown.seat;
    for (id, flight) in world
        .trade
        .flights
        .iter()
        .filter(|(_, flight)| flight.owner == seat && flight.errand == Errand::Shipment)
    {
        let arrival = world_name(world, flight.destination);
        found.push(Notice {
            key: format!("flug:{id}"),
            sheet: Sheet::Needs,
            decision: false,
            urgent: false,
            title: if flight.recalled {
                format!("Versorgungsflug kehrt zurück nach {arrival}")
            } else {
                format!("Versorgungsflug erreicht {arrival}")
            },
            stake: format!("{} {}", grouped(flight.amount), flight.good.label()),
            deadline: Some(flight.arrives),
            happened: Some(flight.departed),
            window: None,
            category: Some("Handel".to_owned()),
            details: vec![
                format!("Von {}", world_name(world, flight.from)),
                format!("Nach {arrival}"),
                format!(
                    "Ankunft in {}",
                    left_label(flight.arrives.0 - round.game_time().0).trim_start_matches("noch ")
                ),
                format!("Fracht: {} {}", grouped(flight.amount), flight.good.label()),
                format!("{} Frachtläufer", flight.freighters),
            ],
            actions: if flight.recalled {
                Vec::new()
            } else {
                vec![NoticeAction {
                    label: "Zurückrufen".to_owned(),
                    name: RECALL.to_owned(),
                    argument: id.to_string(),
                    window: "handel".to_owned(),
                }]
            },
            ..Notice::default()
        });
    }
}

fn consumer_notices(round: &Round, shown: &Look<'_>, found: &mut Vec<Notice>) {
    let world = &shown.world;
    let seat = shown.seat;
    for (key, consumer) in world
        .trade
        .consumers
        .iter()
        .filter(|(_, consumer)| consumer.owner == seat)
    {
        if supplied(world, key) {
            continue;
        }
        let (_, lasts) = consumer_store(consumer, &round.settings, round.game_time());
        let tick = round.value(Param::ClockTickMs);
        let Some(empty) = lasts.map(|ticks| ticks.saturating_mul(tick)) else {
            continue;
        };
        if empty > round.value(Param::TradeSupplyWarnMs) {
            continue;
        }
        found.push(Notice {
            key: format!("nachschub:{key}"),
            sheet: Sheet::Needs,
            decision: true,
            urgent: false,
            title: format!("{} ohne Nachschub", consumer.name),
            stake: format!(
                "Sonst: Treibstoff kostet {} % mehr",
                round.value(Param::TradeUnsuppliedFuelMarkupPercent)
            ),
            deadline: Some(polis_core::GameMs(round.game_time().0 + empty)),
            happened: None,
            window: Some(format!("nachschub:{key}")),
            category: Some("Handel".to_owned()),
            ..Notice::default()
        });
    }
}

/// What a republic world pays of the toll of a foreign market (§91).
fn republic_note(world: &World, terms: &Terms<'_>, from: Place, foreign: bool) -> String {
    let share = routes::republic_toll(world, terms, from);
    if foreign && share < PER_MILLE {
        format!(" · als Republik zahlt die Route {share} ‰ des Zolls")
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use polis_core::trade::{Consumer, PirateArea, Trip};
    use polis_core::{GameMs, Settings};

    use super::*;
    use crate::game::seeds::universe::{furnish, worlds};

    const LEA: PlayerId = PlayerId(1);
    const KALT: PlayerId = PlayerId(2);

    fn play(round: &mut Round, command: TradeCommand) {
        round
            .world
            .apply(&round.settings, GameMs(0), &Command::Trade(command))
            .unwrap();
    }

    /// Lea with Aurelia, Kestrel and Nox; Kaltmark with Eisenfall next door
    /// under a pirate area of his.
    fn round() -> (Round, Place) {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        let settings = Settings::defaults();
        for name in ["Lea", "Kaltmark"] {
            round
                .world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        furnish(&mut round.world, LEA, &worlds("lager-voll").unwrap());
        let capital = round.world.players[&LEA].capital.unwrap();
        let eisen = *round
            .world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| planet.owner.is_none() && place.galaxy == capital.galaxy)
            .unwrap()
            .0;
        round.world.universe.grant(eisen, Some(KALT));
        let planet = round.world.universe.planets.get_mut(&eisen).unwrap();
        planet.name = "Eisenfall".to_owned();
        planet.stock.insert(Good::Tools, 5000);
        round.world.trade.areas.clear();
        round.world.trade.areas.insert(
            1,
            PirateArea {
                name: "Aschennest".to_owned(),
                centre: eisen.system_ref(),
                radius: 1,
                pressure: 700,
                patron: Some(KALT),
            },
        );
        (round, eisen)
    }

    fn texts(view: &Value) -> String {
        view.to_string()
    }

    fn viewer(round: &Round) -> Viewer<'_> {
        Viewer { round, seat: LEA }
    }

    #[test]
    fn the_boerse_shows_kurs_offers_freighters_and_stock() {
        let (mut round, eisen) = round();
        play(
            &mut round,
            TradeCommand::Post {
                player: KALT,
                world: eisen,
                give: Good::Tools,
                give_amount: 1000,
                take: Good::Adamant,
                take_amount: 2400,
            },
        );
        let shown = texts(&view(viewer(&round), "boerse", None).unwrap());
        for fact in [
            "Kurs 100 %",
            "TAUSCHEN BEI DER HANSE",
            "Kaltmark gibt 1.000 Werkzeug",
            "Frachter nötig",
            "Bestand auf Aurelia",
            "Angebot einstellen",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        let act = |name, argument| {
            action(
                viewer(&round),
                Action {
                    window: "boerse",
                    name,
                    argument,
                },
            )
            .unwrap()
        };
        assert!(matches!(
            act(EXCHANGE, "adamant:psikristall:2000"),
            Ok(Command::Trade(TradeCommand::Exchange { .. }))
        ));
        assert!(matches!(
            act(ACCEPT, "7"),
            Ok(Command::Trade(TradeCommand::Accept { offer: 7, .. }))
        ));
        assert!(matches!(
            act(POST, "adamant:2000:psikristall:1333"),
            Ok(Command::Trade(TradeCommand::Post { .. }))
        ));
        assert!(matches!(
            act(WITHDRAW, "3"),
            Ok(Command::Trade(TradeCommand::Withdraw { offer: 3, .. }))
        ));
        assert_eq!(act(ACCEPT, "x"), Err("Keine Zahl: x".to_owned()));
        assert_eq!(act(EXCHANGE, "gold:adamant:1"), Err("Unbekannte Ware: gold".to_owned()));
        assert_eq!(act("tanzen", ""), Err("Unbekannte Handlung: tanzen".to_owned()));
    }

    #[test]
    fn a_plundered_route_says_what_it_lost_and_what_helps() {
        let (mut round, eisen) = round();
        let capital = round.world.players[&LEA].capital.unwrap();
        play(
            &mut round,
            TradeCommand::OpenRoute {
                player: LEA,
                from: capital,
                target: Target::World(eisen),
                good: Good::Promethium,
                cargo: 4000,
            },
        );
        let id = round.world.trade.last_id;
        let route = round.world.trade.routes.get_mut(&id).unwrap();
        route.name = "Aschenweg".to_owned();
        route.last = Some(Trip {
            cargo: 4000,
            lost: 2800,
            delivered: 1200,
            area: Some(1),
            seized: 180,
            privateer: Some(KALT),
            ..Trip::default()
        });
        let handel = texts(&view(viewer(&round), "handel", None).unwrap());
        for fact in [
            "Aschenweg",
            "letzte Fahrt 70 % geplündert",
            "Zoll 10 %",
            "Ware",
            "bringt etwa",
            "Risiko 70 %",
            "Route ziehen",
            "Frachtläufer bauen",
        ] {
            assert!(handel.contains(fact), "{fact} in {handel}");
        }
        let shown = texts(&view(viewer(&round), &format!("route:{id}"), None).unwrap());
        for fact in [
            "Verlust heute 70 %",
            "Kaltmark hält die Hand darüber",
            "Kaperbrief von Kaltmark: 180 Promethium genommen",
            "auf 21 %",
            "130 %",
            "100 %",
            "Geleit stellen",
            "Versichern",
            "NOCH",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        assert!(view(viewer(&round), "route:999", None).is_none());
        let found = notices(&round, LEA);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Aschenweg wird geplündert");
        assert!(found[0].stake.contains("Kaltmark bekommt die Beute"));
        let act = |name, argument: &str| {
            action(
                viewer(&round),
                Action {
                    window: "route:1",
                    name,
                    argument,
                },
            )
            .unwrap()
        };
        let number = id.to_string();
        assert!(matches!(
            act(ESCORT, &number),
            Ok(Command::Trade(TradeCommand::Escort { active: true, .. }))
        ));
        assert!(matches!(
            act(DETOUR, &number),
            Ok(Command::Trade(TradeCommand::Detour { active: true, .. }))
        ));
        assert!(matches!(
            act(INSURE, &number),
            Ok(Command::Trade(TradeCommand::Insure { active: true, .. }))
        ));
        assert!(matches!(
            act(CLOSE, &number),
            Ok(Command::Trade(TradeCommand::CloseRoute { .. }))
        ));
        assert_eq!(act(ESCORT, "999"), Err("Diese Route gehört dir nicht".to_owned()));
        let target = format!("{eisen}:promethium");
        assert!(matches!(
            act(ROUTE, &target),
            Ok(Command::Trade(TradeCommand::OpenRoute { .. }))
        ));
        assert!(matches!(
            act(TOLL, &format!("{capital}:20")),
            Ok(Command::Trade(TradeCommand::SetToll { percent: 20, .. }))
        ));
        assert_eq!(act(TOLL, "1:2"), Err("Kein Ort: 1:2".to_owned()));
        assert!(matches!(
            act(FREIGHTER, ""),
            Ok(Command::Trade(TradeCommand::BuildFreighter { .. }))
        ));
    }

    /// Z04 (studie-v3/metrik/zusammenspiel.js, #220): an escorted route
    /// leaves the sheet; its need comes back when the escort is taken off.
    #[test]
    fn z04_geleit_nimmt_das_anliegen_der_gepluenderten_route_aus_dem_schieber() {
        let (mut round, eisen) = round();
        let capital = round.world.players[&LEA].capital.unwrap();
        play(
            &mut round,
            TradeCommand::OpenRoute {
                player: LEA,
                from: capital,
                target: Target::World(eisen),
                good: Good::Promethium,
                cargo: 4000,
            },
        );
        let id = round.world.trade.last_id;
        let route = round.world.trade.routes.get_mut(&id).unwrap();
        route.name = "Aschenweg".to_owned();
        route.last = Some(Trip {
            cargo: 4000,
            lost: 2800,
            delivered: 1200,
            area: Some(1),
            ..Trip::default()
        });
        let key = format!("route:{id}:pluender");
        let needs = |round: &Round| {
            notices(round, LEA)
                .into_iter()
                .filter(|notice| notice.key == key)
                .map(|notice| notice.title)
                .collect::<Vec<_>>()
        };
        assert_eq!(needs(&round), ["Aschenweg wird geplündert"]);
        play(
            &mut round,
            TradeCommand::Escort {
                player: LEA,
                route: id,
                active: true,
            },
        );
        assert_eq!(needs(&round), Vec::<String>::new(), "escorted: no need in the sheet");
        play(
            &mut round,
            TradeCommand::Escort {
                player: LEA,
                route: id,
                active: false,
            },
        );
        assert_eq!(needs(&round), ["Aschenweg wird geplündert"], "back without the escort");
    }

    #[test]
    fn a_flight_shows_in_the_band_and_can_be_called_back() {
        let (mut round, _) = round();
        let capital = round.world.players[&LEA].capital.unwrap();
        let kestrel = round.world.universe.by_handle(LEA, "kes").unwrap();
        play(
            &mut round,
            TradeCommand::Ship {
                player: LEA,
                from: kestrel,
                destination: capital,
                good: Good::Promethium,
                amount: 12_000,
            },
        );
        let found = notices(&round, LEA);
        let flight = found.iter().find(|notice| notice.key.starts_with("flug:")).unwrap();
        assert_eq!(flight.title, "Versorgungsflug erreicht Aurelia");
        assert!(!flight.decision);
        assert!(flight.details.iter().any(|line| line == "Fracht: 12.000 Promethium"));
        assert!(flight.details.iter().any(|line| line.starts_with("Ankunft in ")));
        assert_eq!(flight.actions[0].label, "Zurückrufen");
        let recall = action(
            viewer(&round),
            Action {
                window: "handel",
                name: RECALL,
                argument: &flight.actions[0].argument,
            },
        );
        assert!(matches!(recall, Some(Ok(Command::Trade(TradeCommand::Recall { .. })))));
    }

    #[test]
    fn a_consumer_without_supply_warns_and_gets_a_route() {
        let (mut round, eisen) = round();
        let kestrel = round.world.universe.by_handle(LEA, "kes").unwrap();
        round
            .world
            .universe
            .planets
            .get_mut(&kestrel)
            .unwrap()
            .stock
            .insert(Good::Cells, 9000);
        polis_core::trade::register(
            &mut round.world,
            "flotte:raub",
            Consumer {
                owner: LEA,
                name: "Raubgeschwader".to_owned(),
                system: eisen.system_ref(),
                need: 2,
                store: 7200,
                counted: GameMs(0),
            },
        );
        let found = notices(&round, LEA);
        let warning = found
            .iter()
            .find(|notice| notice.key == "nachschub:flotte:raub")
            .unwrap();
        assert_eq!(warning.title, "Raubgeschwader ohne Nachschub");
        let shown = texts(&view(viewer(&round), "nachschub:flotte:raub", None).unwrap());
        for fact in [
            "bei Kaltmark",
            "Treibstoff kostet vor Ort 60 % mehr",
            "pendeln",
            "noch 1 h",
            "versorgt",
            "Versorgungsroute legen",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        assert!(view(viewer(&round), "nachschub:keiner", None).is_none());
        let supply = action(
            viewer(&round),
            Action {
                window: "nachschub:flotte:raub",
                name: SUPPLY,
                argument: "flotte:raub",
            },
        );
        let Some(Ok(Command::Trade(TradeCommand::OpenRoute { from, good, .. }))) = supply else {
            panic!("{supply:?}")
        };
        assert_eq!((from, good), (kestrel, Good::Cells));
    }

    #[test]
    fn the_administration_shows_what_runs_by_itself_and_the_minimum() {
        let (mut round, _) = round();
        let nox = round.world.universe.by_handle(LEA, "nox").unwrap();
        round
            .world
            .universe
            .planets
            .get_mut(&nox)
            .unwrap()
            .stock
            .insert(Good::Promethium, 2000);
        let shown = texts(&view(viewer(&round), "verwalt", None).unwrap());
        for fact in [
            "WAS GERADE VON SELBST GESCHIEHT",
            "Noch nichts",
            "Mindestbestand aus",
            "kommt von",
            "3 % Schwund",
            "Kogitator-Doktrin",
            "10.000",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        play(
            &mut round,
            TradeCommand::SetMinimum {
                player: LEA,
                good: Good::Promethium,
                amount: 10_000,
            },
        );
        round.clock.frozen = Some(GameMs(polis_core::trade::hour_ms()));
        let shown = texts(&view(viewer(&round), "verwalt", None).unwrap());
        assert!(shown.contains("Der Nachschub hält Promethium über 10.000"), "{shown}");
        assert!(shown.contains("Promethium kommt von"), "{shown}");
        let minimum = action(
            viewer(&round),
            Action {
                window: "verwalt",
                name: MINIMUM,
                argument: "promethium:20000",
            },
        );
        assert!(matches!(
            minimum,
            Some(Ok(Command::Trade(TradeCommand::SetMinimum { amount: 20_000, .. })))
        ));
        assert_eq!(percent(700), "70 %");
    }
}
