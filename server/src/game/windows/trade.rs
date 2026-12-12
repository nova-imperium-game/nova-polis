//! The windows of trade (okf/features/trade-convoys-pirates.md): the Börse
//! (`boerse`), routes and markets (`handel`), one route (`route:<n>`), a
//! consumer without supply (`nachschub:<key>`) and what runs by itself
//! (`verwalt`); and the notices of trade for the band. The texts are German
//! and carry what the player needs for the decision; the frontend only draws
//! them (`server/resources/js/windows/Handel.tsx`).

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
pub const KEYS: &[&str] = &["boerse", "handel", "verwalt", "route:", "nachschub:"];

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
/// Lay a supply route to a consumer (`data-a` = its key).
pub const SUPPLY: &str = "versorgen";
/// Set a minimum stock (`data-a` = `good:amount`).
pub const MINIMUM: &str = "minimum";

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
    }
}

fn line(text: impl Into<String>, note: Option<String>) -> Line {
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

fn world_name(world: &World, place: Place) -> String {
    world
        .universe
        .planets
        .get(&place)
        .map_or_else(|| place.to_string(), |planet| planet.name.clone())
}

fn stock(world: &World, place: Place, good: Good) -> i64 {
    world
        .universe
        .planets
        .get(&place)
        .map_or(0, |planet| planet.stock_of(good))
}

/// What a viewer sees of trade at the round's time.
struct Look<'view> {
    world: World,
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
        let (offers, own) = self.offer_lines(&terms);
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
                lines: own.into_iter().chain(post).collect(),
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
        match route.leg {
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
        let own = self.route_lines();
        let draw = self.market_lines(&terms);
        let (default, highest) = (
            self.round.value(Param::TradeTollDefaultPercent),
            self.round.value(Param::TradeTollMaxPercent),
        );
        let tolls = self
            .world
            .universe
            .worlds_of(self.seat)
            .map(|(place, planet)| {
                let toll = self.world.trade.toll(&terms, *place);
                Line {
                    text: format!("Zoll auf {}: {toll} %", planet.name),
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
        vec![
            Section {
                heading: "DEINE ROUTEN".to_owned(),
                lines: own,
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
        ]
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
        let next = match route.leg {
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

    fn consumer(&self, key: &str) -> Option<Vec<Section>> {
        let consumer = self
            .world
            .trade
            .consumers
            .get(key)
            .filter(|found| found.owner == self.seat)?;
        let (left, lasts) = consumer_store(consumer, &self.round.settings, self.round.game_time());
        let tick = self.round.value(Param::ClockTickMs);
        let host = self
            .world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| {
                place.system_ref() == consumer.at && planet.owner.is_some_and(|owner| owner != self.seat)
            })
            .and_then(|(_, planet)| planet.owner)
            .map_or_else(String::new, |owner| format!(" bei {}", self.round.name_of(owner)));
        let markup = self.round.value(Param::TradeUnsuppliedFuelMarkupPercent);
        let source = self.cells_source();
        let fed = supplied(&self.world, key);
        Some(vec![
            Section {
                heading: "WO ES STEHT".to_owned(),
                lines: vec![
                    line(format!("{} steht im System {}{host}", consumer.name, consumer.at), None),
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
                        warn: !fed,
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
                        text: if fed {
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
                            key,
                            !fed && source.is_some() && self.free() > 0,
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
                let set = ledger.minimum.get(good).copied().unwrap_or(0);
                let probe = if set > 0 { set } else { steps[0] };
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
                        if set > 0 { grouped(set) } else { "aus".to_owned() }
                    ),
                    note: Some(note),
                    warn: short.is_some(),
                    buttons: steps
                        .iter()
                        .map(|step| button(grouped(*step), MINIMUM, format!("{}:{step}", good.code()), *step != set))
                        .chain(std::iter::once(button(
                            "Aus",
                            MINIMUM,
                            format!("{}:0", good.code()),
                            set > 0,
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
        let mut own = Vec::new();
        for (id, offer) in &self.world.trade.offers {
            let what = format!(
                "{} {} für {} {}",
                grouped(offer.give_amount),
                offer.give.label(),
                grouped(offer.take_amount),
                offer.take.label()
            );
            if offer.owner == self.seat {
                own.push(Line {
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
        (offers, own)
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
        let mut own: Vec<Line> = self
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
        if own.is_empty() {
            own.push(line("Noch keine Route.", None));
        }
        own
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
            .filter_map(|(place, _)| {
                Some((
                    polis_core::trade::distance(&self.world, self.capital.system_ref(), place.system_ref())?,
                    *place,
                ))
            })
            .collect();
        markets.sort();
        let rows = usize::try_from(self.round.value(Param::TradeMarketRows)).unwrap_or(usize::MAX);
        let needed = terms.freighters_for(cargo);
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
                leg: Leg::Outbound {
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
                        "Nach {} ({}) · Zoll {} % · Ware {}",
                        world_name(&self.world, place),
                        self.owner_name(owner),
                        self.world.trade.toll(terms, place),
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
                    "bringt etwa +{} Adamant je Tag · {risk} · Frachter nötig: {needed}",
                    grouped(per_day)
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
                    world_name(&self.world, flight.to)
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
    let mut parts = text.splitn(4, ':');
    let (Some(galaxy), Some(system), Some(position)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(format!("Kein Ort: {text}"));
    };
    let place: Place = format!("{galaxy}:{system}:{position}")
        .parse()
        .map_err(|_| format!("Kein Ort: {text}"))?;
    Ok((place, parts.next().unwrap_or_default()))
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

/// The command an action in a window of trade stands for.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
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
            (ESCORT, _) => {
                let (route, on) = switch(world, player, argument, |route| route.escorted)?;
                TradeCommand::Escort { player, route, on }
            }
            (DETOUR, _) => {
                let (route, on) = switch(world, player, argument, |route| route.detour)?;
                TradeCommand::Detour { player, route, on }
            }
            (INSURE, _) => {
                let (route, on) = switch(world, player, argument, |route| route.insured)?;
                TradeCommand::Insure { player, route, on }
            }
            (CLOSE, _) => TradeCommand::CloseRoute {
                player,
                route: number(argument)?,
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
        let Some(trip) = route.last.as_ref().filter(|trip| trip.lost > 0) else {
            continue;
        };
        let (danger, area) = route_risk(world, &terms, route);
        if danger <= 0 {
            continue;
        }
        let patron = area
            .and_then(|area| world.trade.areas.get(&area))
            .and_then(|found| found.patron);
        let next = match route.leg {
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
        let to = world_name(world, flight.to);
        found.push(Notice {
            key: format!("flug:{id}"),
            sheet: Sheet::Needs,
            decision: false,
            urgent: false,
            title: if flight.recalled {
                format!("Versorgungsflug kehrt zurück nach {to}")
            } else {
                format!("Versorgungsflug erreicht {to}")
            },
            stake: format!("{} {}", grouped(flight.amount), flight.good.label()),
            deadline: Some(flight.arrives),
            happened: Some(flight.departed),
            window: None,
            category: Some("Handel".to_owned()),
            detail: vec![
                format!("Von {}", world_name(world, flight.from)),
                format!("Nach {to}"),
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
