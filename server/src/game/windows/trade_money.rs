//! The window of the money of the Hanse (`hanse`,
//! okf/features/trade-convoys-pirates.md): a letter of credit with its
//! instalments and the embargo, the futures on Richtquarz at the price of the
//! day, and what the Herold names; and its notices for the band. The texts
//! are German; the frontend only draws them.

use polis_core::ordal::{self, Holder};
use polis_core::trade::firm::Bent;
use polis_core::trade::money::{self, Deal};
use polis_core::trade::{Terms, TradeCommand};
use polis_core::universe::PER_MILLE;
use polis_core::{Command, Good, Param, Place, PlayerId, World};
use serde_json::{Value, json};

use super::trade::{button, line, percent, stock, world_name};
use super::universe::{Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{Notice, NoticeAction, Sheet, left_label, span_label};

/// The window key.
pub const WINDOW: &str = "hanse";
/// The window keys of the money of the Hanse.
pub const KEYS: &[&str] = &[WINDOW];

/// Borrow (`data-a` = the amount).
pub const BORROW: &str = "leihen";
/// Borrow from a realm with the bent Kreditgeber (`data-a` = `seat:amount`).
pub const BORROW_FROM: &str = "leihen-bei";
/// Pay back (`data-a` = the amount).
pub const REPAY: &str = "tilgen";
/// Offer Richtquarz on a future (`data-a` = units).
pub const OFFER: &str = "termin";
/// Take a future (`data-a` = its number).
pub const TAKE: &str = "termin-kaufen";
/// Withdraw an own future (`data-a` = its number).
pub const WITHDRAW: &str = "termin-zurueck";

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

    fn adamant(&self) -> i64 {
        stock(&self.world, self.capital, Good::Adamant)
    }

    fn credit_lines(&self) -> Vec<Line> {
        let terms = self.terms();
        let Some(credit) = self.world.trade.credits.get(&self.seat) else {
            let highest = self.round.value(Param::TradeCreditMax);
            let rate = money::interest(&self.world, &terms, self.seat);
            let half = highest / (1 + 1);
            let lenders = self.lender_lines(highest);
            return [
                line(
                    format!("Die Hanse leiht dir bis {} Adamant", grouped(highest)),
                    Some(format!(
                        "Zins {} je Rate auf die Restschuld · {} Raten, alle {} · auf {}",
                        percent(rate),
                        self.round.value(Param::TradeCreditInstalments),
                        span_label(self.round.value(Param::TradeCreditPeriodMs)),
                        world_name(&self.world, self.capital)
                    )),
                ),
                Line {
                    text: "Verpasst du eine Rate: Strafe und Embargo".to_owned(),
                    note: Some(format!(
                        "Strafe {} · Börse und fremde Märkte zu, bis bezahlt · jede verpasste Rate macht spätere Akkreditive teurer",
                        percent(self.round.value(Param::TradeCreditPenaltyPermille))
                    )),
                    warn: false,
                    buttons: vec![
                        button(format!("{} leihen", grouped(half)), BORROW, half.to_string(), half > 0),
                        button(
                            format!("{} leihen", grouped(highest)),
                            BORROW,
                            highest.to_string(),
                            true,
                        ),
                    ],
                },
            ]
            .into_iter()
            .chain(lenders)
            .collect();
        };
        let payment = money::next_payment(credit);
        let creditor = credit
            .lender
            .map_or_else(|| "der Hanse".to_owned(), |giver| self.round.name_of(giver));
        let mut lines = vec![line(
            format!(
                "Schuld bei {creditor}: {} Adamant auf {}",
                grouped(credit.debt),
                world_name(&self.world, credit.world)
            ),
            Some(format!("Zins {} je Rate", percent(credit.interest))),
        )];
        if credit.debt > 0 {
            let short = stock(&self.world, credit.world, Good::Adamant) < payment;
            lines.push(Line {
                text: format!(
                    "Nächste Rate: {} Adamant, {}",
                    grouped(payment),
                    self.left(credit.payable)
                ),
                note: short.then(|| "Das Lager reicht nicht: der Rest wird überfällig".to_owned()),
                warn: short,
                buttons: Vec::new(),
            });
        }
        if credit.overdue > 0 {
            lines.push(Line {
                text: format!("Überfällig: {} Adamant · Embargo der Hanse", grouped(credit.overdue)),
                note: Some("Börse und fremde Märkte sind zu, bis das Überfällige bezahlt ist".to_owned()),
                warn: true,
                buttons: vec![button(
                    "Überfälliges zahlen",
                    REPAY,
                    credit.overdue.to_string(),
                    self.adamant() > 0,
                )],
            });
        }
        let total = credit.debt + credit.overdue;
        lines.push(Line {
            text: format!("Alles tilgen: {} Adamant", grouped(total)),
            note: Some(format!(
                "Auf {}: {} Adamant",
                world_name(&self.world, credit.world),
                grouped(stock(&self.world, credit.world, Good::Adamant))
            )),
            warn: false,
            buttons: vec![button(
                "Tilgen",
                REPAY,
                total.to_string(),
                stock(&self.world, credit.world, Good::Adamant) > 0,
            )],
        });
        lines
    }

    /// The realms with a trading house of the bent Kreditgeber that lend
    /// instead of the Hanse, up to what their capital holds.
    fn lender_lines(&self, highest: i64) -> Vec<Line> {
        self.world
            .trade
            .hanse
            .firms
            .iter()
            .filter(|(giver, found)| **giver != self.seat && found.bent == Bent::Lender)
            .map(|(giver, _)| {
                let held = self
                    .world
                    .players
                    .get(giver)
                    .and_then(|seat| seat.capital)
                    .map_or(0, |home| stock(&self.world, home, Good::Adamant));
                let most = highest.min(held);
                let name = self.round.name_of(*giver);
                Line {
                    text: format!("{name} leiht als Kreditgeber bis {} Adamant", grouped(most)),
                    note: Some("Gleicher Zins wie bei der Hanse; die Raten gehen an das Reich".to_owned()),
                    warn: false,
                    buttons: vec![button(
                        format!("Bei {name} leihen"),
                        BORROW_FROM,
                        format!("{}:{most}", giver.0),
                        most > 0,
                    )],
                }
            })
            .collect()
    }

    fn quartz(&self) -> i64 {
        self.world.ordal.stock.get(&self.seat).copied().unwrap_or(0) / PER_MILLE
    }

    fn deal_text(&self, deal: &Deal) -> String {
        format!("{} liefert {} Richtquarz", self.round.name_of(deal.seller), deal.amount)
    }

    fn future_lines(&self) -> (Vec<Line>, Vec<Line>) {
        let spot = ordal::spot_price(&self.world, &self.round.settings, self.round.game_time());
        let margin = spot.saturating_mul(self.round.value(Param::TradeFutureMarginPermille)) / PER_MILLE;
        let mut market = vec![Line {
            text: format!("Preis des Tages: {} Adamant je Einheit", grouped(spot)),
            note: Some(format!(
                "Lieferung nach {} · der Verkäufer hinterlegt {} des Werts · dein Richtquarz: {}",
                span_label(self.round.value(Param::TradeFutureTermMs)),
                percent(self.round.value(Param::TradeFutureMarginPermille)),
                self.quartz()
            )),
            warn: false,
            buttons: vec![button(
                format!("1 Einheit anbieten (Sicherheit {})", grouped(margin)),
                OFFER,
                "1",
                self.adamant() >= margin,
            )],
        }];
        let mut mine = Vec::new();
        for (id, deal) in &self.world.trade.deals {
            match deal.buyer {
                None if deal.seller == self.seat => mine.push(Line {
                    text: format!("Du bietest {} Richtquarz auf Termin", deal.amount),
                    note: Some(format!(
                        "Sicherheit {} Adamant · läuft {}",
                        grouped(deal.margin),
                        self.left(deal.expires)
                    )),
                    warn: false,
                    buttons: vec![button("Zurückziehen", WITHDRAW, id.to_string(), true)],
                }),
                None => {
                    let price = spot.saturating_mul(deal.amount);
                    market.push(Line {
                        text: self.deal_text(deal),
                        note: Some(format!(
                            "Jetzt {} Adamant · Lieferung {} nach dem Kauf · läuft {}",
                            grouped(price),
                            span_label(self.round.value(Param::TradeFutureTermMs)),
                            self.left(deal.expires)
                        )),
                        warn: false,
                        buttons: vec![button("Kaufen", TAKE, id.to_string(), self.adamant() >= price)],
                    });
                }
                Some(buyer) if deal.seller == self.seat || buyer == self.seat => mine.push(self.running(deal, buyer)),
                Some(_) => {}
            }
        }
        if mine.is_empty() {
            mine.push(line("Du hast kein Termingeschäft.", None));
        }
        (market, mine)
    }

    fn running(&self, deal: &Deal, buyer: PlayerId) -> Line {
        let delivery = money::deal_due(deal);
        if deal.seller == self.seat {
            let short = self.quartz() < deal.amount;
            Line {
                text: format!(
                    "Du lieferst {} Richtquarz an {} für {} Adamant",
                    deal.amount,
                    self.round.name_of(buyer),
                    grouped(deal.total())
                ),
                note: Some(if short {
                    format!(
                        "Fällig {}: dir fehlt Richtquarz, sonst verfällt die Sicherheit von {} Adamant",
                        self.left(delivery),
                        grouped(deal.margin)
                    )
                } else {
                    format!("Fällig {}", self.left(delivery))
                }),
                warn: short,
                buttons: Vec::new(),
            }
        } else {
            line(
                format!("{} für {} Adamant bezahlt", self.deal_text(deal), grouped(deal.total())),
                Some(format!(
                    "Lieferung {} · liefert er nicht, bekommst du dein Adamant zurück",
                    self.left(delivery)
                )),
            )
        }
    }

    fn herold_lines(&self) -> Vec<Line> {
        let mut lines: Vec<Line> = money::named(&self.world)
            .map(|(_, deal)| herold_line(self.round, deal))
            .collect();
        if lines.is_empty() {
            lines.push(line("Der Herold nennt kein Geschäft des Halters von Ordal.", None));
        }
        lines
    }

    fn sections(&self) -> Vec<Section> {
        let (market, mine) = self.future_lines();
        vec![
            Section {
                heading: "AKKREDITIV DER HANSE".to_owned(),
                lines: self.credit_lines(),
            },
            Section {
                heading: "RICHTQUARZ AUF TERMIN".to_owned(),
                lines: market,
            },
            Section {
                heading: "DEINE TERMINGESCHÄFTE".to_owned(),
                lines: mine,
            },
            Section {
                heading: "DER HEROLD NENNT".to_owned(),
                lines: self.herold_lines(),
            },
        ]
    }
}

fn holder_name(round: &Round) -> String {
    match round.world.ordal.holder {
        Holder::Realm(seat) => round.name_of(seat),
        _ => "niemand".to_owned(),
    }
}

fn herold_line(round: &Round, deal: &Deal) -> Line {
    let buyer = deal.buyer.map_or_else(String::new, |seat| round.name_of(seat));
    line(
        format!(
            "{} verkauft {} Richtquarz an {buyer} zu {} Adamant je Einheit",
            round.name_of(deal.seller),
            deal.amount,
            grouped(deal.price)
        ),
        Some(format!("{} hält Ordal und setzt den Preis mit", holder_name(round))),
    )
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

/// What the window of the Hanse shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    if window_key != WINDOW {
        return None;
    }
    let shown = look(viewer.round, viewer.seat)?;
    Some(json!({ "title": "Geld der Hanse", "sections": shown.sections() }))
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("Keine Zahl: {text}"))
}

/// The command of an action in the window of the Hanse.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    if action.window != WINDOW {
        return None;
    }
    let player = viewer.seat;
    let capital = viewer.round.world.players.get(&player).and_then(|seat| seat.capital);
    let argument = action.argument;
    let command = || -> Result<TradeCommand, String> {
        let capital = capital.ok_or_else(|| "Du hast keine Hauptwelt".to_owned())?;
        Ok(match action.name {
            BORROW => TradeCommand::Borrow {
                player,
                world: capital,
                amount: number(argument)?,
                lender: None,
            },
            BORROW_FROM => {
                let (giver, amount) = argument
                    .split_once(':')
                    .ok_or_else(|| format!("Kein Kreditgeber: {argument}"))?;
                TradeCommand::Borrow {
                    player,
                    world: capital,
                    amount: number(amount)?,
                    lender: Some(PlayerId(number(giver)?)),
                }
            }
            REPAY => TradeCommand::Repay {
                player,
                amount: number(argument)?,
            },
            OFFER => TradeCommand::OfferFuture {
                player,
                world: capital,
                amount: number(argument)?,
            },
            TAKE => TradeCommand::TakeFuture {
                player,
                deal: number(argument)?,
                world: capital,
            },
            WITHDRAW => TradeCommand::WithdrawFuture {
                player,
                deal: number(argument)?,
            },
            other => return Err(format!("Unbekannte Handlung: {other}")),
        })
    };
    Some(command().map(Command::Trade))
}

/// The notices of the Hanse: the own embargo, a delivery the seller cannot
/// make, and what the Herold names to everyone.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let Some(shown) = look(round, seat) else {
        return Vec::new();
    };
    let world = &shown.world;
    let mut found = Vec::new();
    if let Some(credit) = world.trade.credits.get(&seat).filter(|credit| credit.overdue > 0) {
        found.push(Notice {
            key: "hanse:embargo".to_owned(),
            sheet: Sheet::Needs,
            decision: true,
            urgent: true,
            title: "Embargo der Hanse".to_owned(),
            stake: format!("Überfällig: {} Adamant", grouped(credit.overdue)),
            window: Some(WINDOW.to_owned()),
            category: Some("Handel".to_owned()),
            details: vec![
                "Die Börse und fremde Märkte sind für dein Reich zu.".to_owned(),
                "Routen zu fremden Märkten bringen ihre Ladung zurück.".to_owned(),
            ],
            actions: vec![NoticeAction {
                label: "Überfälliges zahlen".to_owned(),
                name: REPAY.to_owned(),
                argument: credit.overdue.to_string(),
                window: WINDOW.to_owned(),
            }],
            ..Notice::default()
        });
    }
    for (id, deal) in &world.trade.deals {
        if deal.seller == seat && deal.buyer.is_some() && shown.quartz() < deal.amount {
            found.push(Notice {
                key: format!("termin:{id}"),
                sheet: Sheet::Needs,
                decision: true,
                urgent: false,
                title: format!("Dir fehlt Richtquarz für das Termingeschäft {id}"),
                stake: format!("Sonst verfällt die Sicherheit von {} Adamant", grouped(deal.margin)),
                deadline: deal.delivery,
                window: Some(WINDOW.to_owned()),
                category: Some("Handel".to_owned()),
                ..Notice::default()
            });
        }
        if deal.named {
            let told = herold_line(round, deal);
            found.push(Notice {
                key: format!("herold:termin:{id}"),
                sheet: Sheet::Universe,
                title: format!("Herold: {} handelt Richtquarz auf Termin", holder_name(round)),
                stake: told.text,
                deadline: deal.delivery,
                window: Some(WINDOW.to_owned()),
                category: Some("Herold".to_owned()),
                details: told.note.into_iter().collect(),
                ..Notice::default()
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use polis_core::{GameMs, Settings};

    use super::*;
    use crate::game::notices::Notice;

    const LEA: PlayerId = PlayerId(1);
    const KALT: PlayerId = PlayerId(2);

    fn play(round: &mut Round, command: TradeCommand) {
        round
            .world
            .apply(&round.settings, GameMs(0), &Command::Trade(command))
            .unwrap();
    }

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        let settings = Settings::defaults();
        for name in ["Lea", "Kaltmark"] {
            round
                .world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        for seat in [LEA, KALT] {
            let capital = capital(&round, seat);
            let planet = round.world.universe.planets.get_mut(&capital).unwrap();
            planet.stock.insert(Good::Adamant, 30_000);
        }
        round
    }

    fn capital(round: &Round, seat: PlayerId) -> Place {
        round.world.players[&seat].capital.unwrap()
    }

    fn shown(round: &Round, seat: PlayerId) -> String {
        view(Viewer { round, seat }, WINDOW, None).unwrap().to_string()
    }

    fn act(round: &Round, name: &str, argument: &str) -> Result<Command, String> {
        action(
            Viewer { round, seat: LEA },
            Action {
                window: WINDOW,
                name,
                argument,
            },
        )
        .unwrap()
    }

    fn keys(notices: &[Notice]) -> Vec<String> {
        notices.iter().map(|notice| notice.key.clone()).collect()
    }

    #[test]
    fn a_house_of_lenders_offers_its_letter_and_is_named_as_creditor() {
        let mut round = round();
        assert!(!shown(&round, LEA).contains("leiht als Kreditgeber"));
        round.world.trade.hanse.firms.insert(
            KALT,
            polis_core::trade::firm::Firm {
                bent: Bent::Lender,
                chosen: GameMs(0),
            },
        );
        let text = shown(&round, LEA);
        assert!(
            text.contains("Kaltmark leiht als Kreditgeber bis 20.000 Adamant"),
            "{text}"
        );
        assert!(text.contains("Bei Kaltmark leihen"), "{text}");
        assert!(!shown(&round, KALT).contains("leiht als Kreditgeber"));
        let theirs = capital(&round, KALT);
        let planet = round.world.universe.planets.get_mut(&theirs).unwrap();
        planet.stock.insert(Good::Adamant, 1234);
        let text = shown(&round, LEA);
        assert!(text.contains("bis 1.234 Adamant"), "{text}");
        let home = capital(&round, LEA);
        assert_eq!(
            act(&round, BORROW_FROM, "2:500"),
            Ok(Command::Trade(TradeCommand::Borrow {
                player: LEA,
                world: home,
                amount: 500,
                lender: Some(KALT),
            }))
        );
        assert_eq!(act(&round, BORROW_FROM, "500"), Err("Kein Kreditgeber: 500".to_owned()));
        assert_eq!(act(&round, BORROW_FROM, "x:500"), Err("Keine Zahl: x".to_owned()));
        play(
            &mut round,
            TradeCommand::Borrow {
                player: LEA,
                world: home,
                amount: 500,
                lender: Some(KALT),
            },
        );
        let text = shown(&round, LEA);
        assert!(text.contains("Schuld bei Kaltmark: 500 Adamant"), "{text}");
    }

    #[test]
    fn the_window_offers_a_letter_and_answers_its_actions() {
        let round = round();
        let text = shown(&round, LEA);
        for fact in [
            "AKKREDITIV DER HANSE",
            "Die Hanse leiht dir bis 20.000 Adamant",
            "Zins 3 % je Rate",
            "4 Raten",
            "10.000 leihen",
            "Strafe 10 %",
            "Preis des Tages: 25.000 Adamant je Einheit",
            "1 Einheit anbieten (Sicherheit 5.000)",
            "Du hast kein Termingeschäft.",
            "Der Herold nennt kein Geschäft",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "boerse",
                None
            )
            .is_none()
        );
        let home = capital(&round, LEA);
        assert_eq!(
            act(&round, BORROW, "500"),
            Ok(Command::Trade(TradeCommand::Borrow {
                player: LEA,
                world: home,
                amount: 500,
                lender: None,
            }))
        );
        assert_eq!(
            act(&round, REPAY, "7"),
            Ok(Command::Trade(TradeCommand::Repay { player: LEA, amount: 7 }))
        );
        assert_eq!(
            act(&round, OFFER, "1"),
            Ok(Command::Trade(TradeCommand::OfferFuture {
                player: LEA,
                world: home,
                amount: 1
            }))
        );
        assert_eq!(
            act(&round, TAKE, "3"),
            Ok(Command::Trade(TradeCommand::TakeFuture {
                player: LEA,
                deal: 3,
                world: home
            }))
        );
        assert_eq!(
            act(&round, WITHDRAW, "4"),
            Ok(Command::Trade(TradeCommand::WithdrawFuture { player: LEA, deal: 4 }))
        );
        assert_eq!(act(&round, BORROW, "x"), Err("Keine Zahl: x".to_owned()));
        assert_eq!(act(&round, "tanzen", ""), Err("Unbekannte Handlung: tanzen".to_owned()));
        let elsewhere = action(
            Viewer {
                round: &round,
                seat: LEA,
            },
            Action {
                window: "boerse",
                name: BORROW,
                argument: "1",
            },
        );
        assert!(elsewhere.is_none());
        assert_eq!(keys(&notices(&round, LEA)), Vec::<String>::new());
    }

    #[test]
    fn a_letter_shows_its_instalment_and_an_embargo_warns() {
        let mut round = round();
        let home = capital(&round, LEA);
        play(
            &mut round,
            TradeCommand::Borrow {
                player: LEA,
                world: home,
                amount: 20_000,
                lender: None,
            },
        );
        let text = shown(&round, LEA);
        for fact in [
            "Schuld bei der Hanse: 20.000 Adamant",
            "Nächste Rate: 5.600 Adamant",
            "Alles tilgen: 20.000 Adamant",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(!text.contains("Das Lager reicht nicht"), "{text}");
        assert_eq!(keys(&notices(&round, LEA)), Vec::<String>::new());
        // the world runs dry and the instalment is missed
        let planet = round.world.universe.planets.get_mut(&home).unwrap();
        planet.stock.insert(Good::Adamant, 600);
        let text = shown(&round, LEA);
        assert!(text.contains("Das Lager reicht nicht"), "{text}");
        let mut credit = round.world.trade.credits[&LEA].clone();
        credit.overdue = 5_500;
        round.world.trade.credits.insert(LEA, credit);
        let text = shown(&round, LEA);
        assert!(text.contains("Überfällig: 5.500 Adamant · Embargo der Hanse"), "{text}");
        let found = notices(&round, LEA);
        assert_eq!(keys(&found), ["hanse:embargo"]);
        assert!(found[0].urgent && found[0].decision);
        assert_eq!(found[0].actions[0].argument, "5500");
        assert_eq!(keys(&notices(&round, KALT)), Vec::<String>::new());
    }

    #[test]
    fn futures_show_to_seller_and_buyer_and_the_herold_names_the_holder() {
        let mut round = round();
        let (lea_home, kalt_home) = (capital(&round, LEA), capital(&round, KALT));
        play(
            &mut round,
            TradeCommand::OfferFuture {
                player: LEA,
                world: lea_home,
                amount: 1,
            },
        );
        let deal = *round.world.trade.deals.keys().next().unwrap();
        assert!(shown(&round, LEA).contains("Du bietest 1 Richtquarz auf Termin"));
        let offered = shown(&round, KALT);
        assert!(offered.contains("Lea liefert 1 Richtquarz"), "{offered}");
        assert!(offered.contains("Jetzt 25.000 Adamant"), "{offered}");
        round.world.ordal.holder = Holder::Realm(LEA);
        play(
            &mut round,
            TradeCommand::TakeFuture {
                player: KALT,
                deal,
                world: kalt_home,
            },
        );
        let seller = shown(&round, LEA);
        assert!(
            seller.contains("Du lieferst 1 Richtquarz an Kaltmark für 25.000 Adamant"),
            "{seller}"
        );
        assert!(seller.contains("dir fehlt Richtquarz"), "{seller}");
        assert!(shown(&round, KALT).contains("für 25.000 Adamant bezahlt"));
        let herold = "Lea verkauft 1 Richtquarz an Kaltmark zu 25.000 Adamant je Einheit";
        assert!(shown(&round, KALT).contains(herold));
        assert_eq!(
            keys(&notices(&round, LEA)),
            [format!("termin:{deal}"), format!("herold:termin:{deal}")]
        );
        let told = notices(&round, KALT);
        assert_eq!(keys(&told), [format!("herold:termin:{deal}")]);
        assert_eq!(told[0].title, "Herold: Lea handelt Richtquarz auf Termin");
        assert_eq!(told[0].stake, herold);
        // with Richtquarz in stock the seller is told nothing more
        round.world.ordal.stock.insert(LEA, 1000);
        assert_eq!(keys(&notices(&round, LEA)), [format!("herold:termin:{deal}")]);
        assert!(!shown(&round, LEA).contains("dir fehlt Richtquarz"));
    }
}
