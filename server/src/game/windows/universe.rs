//! The windows of the worlds (okf/features/universe-worlds.md): the list of
//! own worlds for the menu (`welten`), the tabs of a world
//! (`world:<handle>:bauen`, `world:<handle>:ueber`) and the window of a good
//! that is short (`world:<handle>:ware:<good>`). The texts are German and
//! carry what the player needs for the decision; the frontend only draws them.

use laravel::time::SignedDuration;
use polis_core::universe::{Facility, Good, Planet, Rates};
use polis_core::{Command, Param, Place, PlayerId, World};
use serde::Serialize;
use serde_json::{Value, json};

use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{self, Notice, Sheet};

/// The window keys of the worlds.
pub const KEYS: &[&str] = &["welten", "world:"];

/// The page „Bauen“.
const BUILD: &str = "bauen";
/// The page „Überblick“.
const OVERVIEW: &str = "ueber";
/// The window of a good that is short.
const GOOD: &str = "ware";
/// Raise a facility (`data-a` = its code).
pub const RAISE: &str = "ausbauen";
/// Put up a workshop (`data-a` = the code of its good).
pub const WORKSHOP: &str = "werkstatt";
/// Take a workshop down (`data-a` = the code of its good).
pub const CLEAR: &str = "abbauen";

/// A button of a line: an action of the window or a window to open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Button {
    /// The label.
    pub label: String,
    /// `data-n`.
    pub name: String,
    /// `data-a`.
    pub argument: String,
    /// Whether it can be pressed.
    pub enabled: bool,
    /// A number the player sets before pressing; it is sent as `:<n>` after
    /// the argument.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
}

/// One line of a section.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Line {
    /// What it is.
    pub text: String,
    /// What it costs, brings or means.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether it is bad news.
    pub warn: bool,
    /// The buttons.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub buttons: Vec<Button>,
}

/// A section of a window.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Section {
    /// The heading, in capitals as in the study.
    pub heading: String,
    /// The lines.
    pub lines: Vec<Line>,
}

/// Numbers as Germans write them: 1.960.
#[must_use]
pub fn grouped(number: i64) -> String {
    let digits = number.unsigned_abs().to_string();
    let mut written = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(GROUP) {
            written.push('.');
        }
        written.push(digit);
    }
    if number < 0 { format!("-{written}") } else { written }
}

/// Digits per group.
const GROUP: usize = 3;

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

fn line(text: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        ..Line::default()
    }
}

/// What a world and its numbers look like at the round's time.
struct Look<'view> {
    world: &'view World,
    round: &'view Round,
    place: Place,
    planet: &'view Planet,
    handle: String,
    rates: Rates,
}

impl Look<'_> {
    fn per_hour(&self, per_tick: i64) -> i64 {
        let tick = self.round.value(Param::ClockTickMs).max(1);
        let hour = i64::try_from(SignedDuration::from_hours(1).as_millis()).unwrap_or(i64::MAX);
        per_tick.saturating_mul(hour / tick)
    }

    fn tick_ms(&self) -> i64 {
        self.round.value(Param::ClockTickMs)
    }

    /// Wanted per tick by the people, made per tick on this world.
    fn short_goods(&self) -> Vec<(Good, i64)> {
        let tick = self.planet.clone().step(&self.rates);
        self.planet
            .wants
            .iter()
            .filter_map(|(good, wanted)| {
                let made = tick.made.get(good).copied().unwrap_or(0);
                let stock = self.planet.stock_of(*good);
                (made < *wanted && stock < wanted.saturating_mul(self.round.value(Param::WorldsShortTicks)))
                    .then_some((*good, wanted - made))
            })
            .collect()
    }

    fn energy_line(&self) -> Line {
        let energy = self.planet.energy(&self.rates);
        if energy.is_short() {
            Line {
                text: format!("Energie {} von {}", grouped(energy.made), grouped(energy.needed)),
                note: Some(format!(
                    "Die Förderer laufen gedrosselt mit {} ‰ und fördern weniger.",
                    energy.share
                )),
                warn: true,
                buttons: Vec::new(),
            }
        } else {
            Line {
                text: format!(
                    "Energie {} von {} gebraucht",
                    grouped(energy.made),
                    grouped(energy.needed)
                ),
                note: Some("Reicht für alle Förderer.".to_owned()),
                ..Line::default()
            }
        }
    }

    fn facility_line(&self, facility: Facility) -> Line {
        let level = self.planet.level(facility);
        let price = self.planet.cost(facility, &self.round.settings, self.round.game_time());
        let affords = self.planet.affords(price);
        let gain = match facility.mines() {
            Some(good) => {
                let mut next = self.planet.clone();
                next.facilities.insert(facility, level + 1);
                let more = next.output(good, &self.rates) - self.planet.output(good, &self.rates);
                format!(" · +{} {}/h", grouped(self.per_hour(more)), good.label())
            }
            None if facility == Facility::SunCathedral => {
                format!(" · +{} Energie", grouped(self.rates.cathedral_energy))
            }
            None => format!(" · +{} Lager je Rohstoff", grouped(self.rates.vault_store)),
        };
        Line {
            text: format!("{} St. {level}", facility.label()),
            note: Some(format!(
                "St. {}: {} Adamant, {} Psikristall{gain} · {}",
                level + 1,
                grouped(price.adamant),
                grouped(price.psikristall),
                if affords { "bezahlbar" } else { "zu teuer" }
            )),
            warn: false,
            buttons: vec![button("Ausbauen", RAISE, facility.code(), affords)],
        }
    }

    fn workshop_price(&self) -> i64 {
        self.round.value(Param::WorldsWorkshopCostAdamant)
    }

    fn can_place(&self, good: Good) -> bool {
        good.can_be_made_on(self.planet.kind)
            && self.planet.free_slots() > 0
            && self.planet.stock_of(Good::Adamant) >= self.workshop_price()
    }

    fn chain(good: Good) -> String {
        let inputs: Vec<&str> = good.inputs().iter().map(|input| input.label()).collect();
        if inputs.is_empty() {
            good.label().to_owned()
        } else {
            format!("{} › {}", inputs.join(" + "), good.label())
        }
    }

    fn build(&self) -> Vec<Section> {
        let mut facilities = vec![self.energy_line()];
        facilities.extend(Facility::ALL.iter().map(|facility| self.facility_line(*facility)));
        let free = self.planet.free_slots();
        let mut workshops = vec![Line {
            text: format!(
                "{} von {} Werkplätzen belegt · {} {} frei",
                self.planet.workshops.len(),
                self.planet.slots,
                free,
                if free == 1 { "Werkplatz" } else { "Werkplätze" }
            ),
            note: Some(format!(
                "Eine Werkstatt kostet {} Adamant.",
                grouped(self.workshop_price())
            )),
            ..Line::default()
        }];
        for good in &self.planet.workshops {
            workshops.push(Line {
                text: format!("{} ({})", good.workshop().unwrap_or_default(), good.label()),
                note: Some(Self::chain(*good)),
                warn: false,
                buttons: vec![button("Abbauen", CLEAR, good.code(), true)],
            });
        }
        let mut short = Vec::new();
        for (good, missing) in self.short_goods() {
            short.push(Line {
                text: format!("{}: {}/h zu wenig", good.label(), grouped(self.per_hour(missing))),
                note: Some(format!(
                    "{} · gebraucht von: {}",
                    Self::chain(good),
                    good.wanted_by().map_or("niemandem", |estate| estate.label())
                )),
                warn: true,
                buttons: vec![button(
                    format!("{} fehlt", good.label()),
                    "open",
                    format!("world:{}:{GOOD}:{}", self.handle, good.code()),
                    true,
                )],
            });
        }
        let mut choices = vec![line("Auf einen freien Werkplatz:")];
        choices.extend(
            Good::ALL
                .iter()
                .filter(|good| good.can_be_made_on(self.planet.kind))
                .map(|good| Line {
                    text: Self::chain(*good),
                    note: Some(format!(
                        "{}{}",
                        good.workshop().unwrap_or_default(),
                        good.wanted_by()
                            .map_or_else(String::new, |estate| format!(" · für {}", estate.label()))
                    )),
                    warn: false,
                    buttons: vec![button(good.label(), WORKSHOP, good.code(), self.can_place(*good))],
                }),
        );
        let mut sections = vec![Section {
            heading: "BAUTEN".to_owned(),
            lines: facilities,
        }];
        if !short.is_empty() {
            sections.push(Section {
                heading: "ES FEHLT".to_owned(),
                lines: short,
            });
        }
        sections.push(Section {
            heading: "WERKPLÄTZE".to_owned(),
            lines: workshops,
        });
        sections.push(Section {
            heading: "WERKSTATT BAUEN".to_owned(),
            lines: choices,
        });
        sections
    }

    fn overview(&self) -> Vec<Section> {
        let mut issues = vec![];
        let energy = self.planet.energy(&self.rates);
        let mut power = self.energy_line();
        if energy.is_short() {
            power.note = Some(format!(
                "{} Abhilfe: Sonnenkathedrale ausbauen.",
                power.note.unwrap_or_default()
            ));
            let price = self
                .planet
                .cost(Facility::SunCathedral, &self.round.settings, self.round.game_time());
            power.buttons = vec![button(
                "Sonnenkathedrale ausbauen",
                RAISE,
                Facility::SunCathedral.code(),
                self.planet.affords(price),
            )];
        }
        issues.push(power);
        let tick = self.planet.clone().step(&self.rates);
        let warning = self.round.value(Param::WorldsFullWarning);
        let mut stock = Vec::new();
        for good in Good::ALL {
            let amount = self.planet.stock_of(*good);
            let store = self.planet.store(*good, &self.rates);
            let change = tick.change_of(*good);
            if amount == 0 && change == 0 {
                continue;
            }
            let mut entry = Line {
                text: format!("{} {} / {}", good.label(), grouped(amount), grouped(store)),
                note: Some(format!("{:+}/h", self.per_hour(change))),
                warn: false,
                buttons: Vec::new(),
            };
            let nearly = amount.saturating_mul(polis_core::universe::PER_MILLE) >= store.saturating_mul(warning);
            if good.is_raw() && nearly {
                let full = self.planet.ticks_until_full(*good, &self.rates);
                let when = full.map_or_else(
                    || "Lager voll".to_owned(),
                    |ticks| {
                        if ticks == 0 {
                            "Lager voll, was mehr kommt, geht verloren".to_owned()
                        } else {
                            format!(
                                "läuft voll: {}",
                                notices::left_label(ticks.saturating_mul(self.tick_ms()))
                            )
                        }
                    },
                );
                let price = self
                    .planet
                    .cost(Facility::Vault, &self.round.settings, self.round.game_time());
                entry.note = Some(format!(
                    "{} · {when}. Abhilfe: Gewölbe ausbauen (+{} Lager) oder verschicken.",
                    entry.note.unwrap_or_default(),
                    grouped(self.rates.vault_store)
                ));
                entry.warn = true;
                entry.buttons = vec![button(
                    "Gewölbe ausbauen",
                    RAISE,
                    Facility::Vault.code(),
                    self.planet.affords(price),
                )];
            }
            stock.push(entry);
        }
        vec![
            Section {
                heading: "LAGE".to_owned(),
                lines: issues,
            },
            Section {
                heading: "LAGER".to_owned(),
                lines: stock,
            },
        ]
    }

    fn good(&self, good: Good, seat: PlayerId) -> Vec<Section> {
        let wanted = self.planet.wants.get(&good).copied().unwrap_or(0);
        let made = self
            .planet
            .clone()
            .step(&self.rates)
            .made
            .get(&good)
            .copied()
            .unwrap_or(0);
        let missing = (wanted - made).max(0);
        let inputs: Vec<&str> = good.inputs().iter().map(|input| input.label()).collect();
        let origin = if inputs.is_empty() {
            format!(
                "Entsteht in der {} ohne Vorprodukt.",
                good.workshop().unwrap_or("Förderung")
            )
        } else {
            format!(
                "Entsteht aus {} in der {}.",
                inputs.join(" und "),
                good.workshop().unwrap_or_default()
            )
        };
        let summary = vec![
            Line {
                text: format!(
                    "Auf {} fehlen noch {} {} je Stunde",
                    self.planet.name,
                    grouped(self.per_hour(missing)),
                    good.label()
                ),
                note: Some(format!(
                    "Gebraucht von: {}. Fehlt es länger, sinkt ihre Zufriedenheit.",
                    good.wanted_by().map_or("niemandem", |estate| estate.label())
                )),
                warn: missing > 0,
                buttons: Vec::new(),
            },
            Line {
                text: origin,
                note: Some(Self::chain(good)),
                warn: false,
                buttons: good.workshop().map_or_else(Vec::new, |workshop| {
                    vec![button(
                        format!("{workshop} bauen"),
                        WORKSHOP,
                        good.code(),
                        self.can_place(good),
                    )]
                }),
            },
        ];
        let mut worlds = Vec::new();
        for (place, planet) in self.world.universe.worlds_of(seat) {
            let tick = planet.clone().step(&self.rates);
            worlds.push(Line {
                text: format!("{}: {} auf Lager", planet.name, grouped(planet.stock_of(good))),
                note: Some(format!(
                    "macht {}/h · braucht {}/h{}",
                    grouped(self.per_hour(tick.made.get(&good).copied().unwrap_or(0))),
                    grouped(self.per_hour(planet.wants.get(&good).copied().unwrap_or(0))),
                    if good.can_be_made_on(planet.kind) {
                        ""
                    } else {
                        " · kann es nicht herstellen"
                    }
                )),
                warn: false,
                buttons: if *place == self.place {
                    Vec::new()
                } else {
                    vec![button(
                        "Bauen",
                        "p6wgo",
                        format!("{}:{BUILD}", self.world.universe.handle(*place)),
                        true,
                    )]
                },
            });
        }
        vec![
            Section {
                heading: good.label().to_uppercase(),
                lines: summary,
            },
            Section {
                heading: "WELT FÜR WELT".to_owned(),
                lines: worlds,
            },
        ]
    }
}

/// A world window key: the world's handle, the page and what follows.
fn parse(window_key: &str) -> Option<(&str, &str, Option<&str>)> {
    let rest = window_key.strip_prefix("world:")?;
    let (handle, after) = rest.split_once(':')?;
    Some(match after.split_once(':') {
        Some((page, more)) => (handle, page, Some(more)),
        None => (handle, after, None),
    })
}

fn look<'view>(world: &'view World, round: &'view Round, seat: PlayerId, handle: &str) -> Option<Look<'view>> {
    let place = world.universe.by_handle(seat, handle)?;
    let planet = world.universe.planets.get(&place)?;
    Some(Look {
        world,
        round,
        place,
        planet,
        handle: handle.to_owned(),
        rates: Rates::valid_at(&round.settings, round.game_time()).kept(polis_core::politics::output_share(
            world,
            &round.settings,
            round.game_time(),
            place,
        )),
    })
}

/// The alert of a world for the menu: its title and page.
fn alert(look: &Look<'_>) -> Option<(String, &'static str)> {
    if look.planet.energy(&look.rates).is_short() {
        return Some(("Energie fehlt".to_owned(), OVERVIEW));
    }
    let warning = look.round.value(Param::WorldsFullWarning);
    let full = Good::RAW.iter().any(|good| {
        look.planet
            .stock_of(*good)
            .saturating_mul(polis_core::universe::PER_MILLE)
            >= look.planet.store(*good, &look.rates).saturating_mul(warning)
    });
    if full {
        return Some(("Lager voll".to_owned(), OVERVIEW));
    }
    look.short_goods()
        .first()
        .map(|(good, _)| (format!("{} fehlt", good.label()), BUILD))
}

/// The worlds of the player for the menu: the capital first, then by place.
fn world_list(world: &World, round: &Round, seat: PlayerId) -> Value {
    let capital = world.players.get(&seat).and_then(|player| player.capital);
    let mut places: Vec<Place> = world.universe.worlds_of(seat).map(|(place, _)| *place).collect();
    places.sort_by_key(|place| (Some(*place) != capital, *place));
    let rows: Vec<Value> = places
        .iter()
        .filter_map(|place| {
            let handle = world.universe.handle(*place);
            let shown = look(world, round, seat, &handle)?;
            let warn = alert(&shown);
            Some(json!({
                "handle": handle,
                "name": shown.planet.name,
                "place": place.to_string(),
                "capital": Some(*place) == capital,
                "alert": warn.map(|(title, page)| json!({ "title": title, "tab": page })),
            }))
        })
        .collect();
    let limit = usize::try_from(round.value(Param::WorldsMenuRows)).unwrap_or(usize::MAX);
    let menu: Vec<Value> = rows
        .iter()
        .filter(|listed| listed["capital"] == true || !listed["alert"].is_null())
        .take(limit)
        .cloned()
        .collect();
    json!({ "worlds": rows, "menu": menu })
}

/// What a window of the worlds shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let world = viewer.round.world_now();
    if window_key == "welten" {
        return Some(world_list(&world, viewer.round, viewer.seat));
    }
    let (handle, page, rest) = parse(window_key)?;
    let shown = look(&world, viewer.round, viewer.seat, handle)?;
    let (title, sections) = match (page, rest) {
        (BUILD, None) => (format!("{}: Bauen", shown.planet.name), shown.build()),
        (OVERVIEW, None) => (format!("{}: Überblick", shown.planet.name), shown.overview()),
        (GOOD, Some(code)) => {
            let good = Good::from_code(code)?;
            (
                format!("{}: {}", shown.planet.name, good.label()),
                shown.good(good, viewer.seat),
            )
        }
        _ => return None,
    };
    Some(json!({
        "title": title,
        "world": {
            "handle": shown.handle,
            "name": shown.planet.name,
            "place": shown.place.to_string(),
            "kind": shown.planet.kind.label(),
        },
        "tabs": [
            { "key": format!("{}:{BUILD}", shown.handle), "label": "Bauen", "active": page == BUILD },
            { "key": format!("{}:{OVERVIEW}", shown.handle), "label": "Überblick", "active": page == OVERVIEW },
        ],
        "sections": sections,
    }))
}

/// The command of an action in a world window.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let (handle, _tab, _rest) = parse(action.window)?;
    let world = viewer.round.world.universe.by_handle(viewer.seat, handle);
    let Some(world) = world else {
        return Some(Err("Diese Welt gehört dir nicht".to_owned()));
    };
    let player = viewer.seat;
    Some(match action.name {
        RAISE => Facility::from_code(action.argument)
            .map(|facility| Command::Raise {
                player,
                world,
                facility,
            })
            .ok_or_else(|| format!("Unbekannter Bau: {}", action.argument)),
        WORKSHOP | CLEAR => Good::from_code(action.argument)
            .map(|good| {
                if action.name == WORKSHOP {
                    Command::PlaceWorkshop { player, world, good }
                } else {
                    Command::ClearWorkshop { player, world, good }
                }
            })
            .ok_or_else(|| format!("Unbekannte Ware: {}", action.argument)),
        _ => return None,
    })
}

/// The notices of the worlds for the band: energy short, a store running
/// full, a good the people want and do not get.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let world = round.world_now();
    let places: Vec<Place> = world.universe.worlds_of(seat).map(|(place, _)| *place).collect();
    let mut found = Vec::new();
    for place in places {
        let handle = world.universe.handle(place);
        let Some(shown) = look(&world, round, seat, &handle) else {
            continue;
        };
        let name = &shown.planet.name;
        let energy = shown.planet.energy(&shown.rates);
        if energy.is_short() {
            found.push(notice(
                format!("welt:{handle}:energie"),
                format!(
                    "{name}: Energie {} von {}",
                    grouped(energy.made),
                    grouped(energy.needed)
                ),
                "Sonst: die Förderer fördern weniger.".to_owned(),
                format!("world:{handle}:{OVERVIEW}"),
            ));
        }
        for good in Good::RAW {
            if let Some(ticks) = shown.planet.ticks_until_full(*good, &shown.rates)
                && ticks.saturating_mul(round.value(Param::ClockTickMs)) <= round.value(Param::WorldsFullNoticeMs)
            {
                found.push(notice(
                    format!("welt:{handle}:lager:{}", good.code()),
                    format!("{name}: {}-Lager läuft voll", good.label()),
                    "Sonst: was mehr kommt, geht verloren.".to_owned(),
                    format!("world:{handle}:{OVERVIEW}"),
                ));
            }
        }
        for (good, _) in shown.short_goods() {
            found.push(notice(
                format!("welt:{handle}:bedarf:{}", good.code()),
                format!("{name} braucht {}", good.label()),
                format!(
                    "Sonst: die {} bleiben unzufrieden.",
                    good.wanted_by().map_or("Leute", |estate| estate.label())
                ),
                format!("world:{handle}:{GOOD}:{}", good.code()),
            ));
        }
    }
    found
}

fn notice(notice_key: String, title: String, stake: String, window: String) -> Notice {
    Notice {
        key: notice_key,
        sheet: Sheet::Needs,
        decision: true,
        urgent: false,
        title,
        stake,
        deadline: None,
        happened: None,
        window: Some(window),
        category: Some("Welten".to_owned()),
        ..Notice::default()
    }
}

#[cfg(test)]
mod tests {
    use polis_core::{GameMs, Settings};
    use serde_json::Value;

    use super::*;
    use crate::game::seeds::universe::{furnish, worlds};

    fn round(scenario: &str) -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .world
            .apply(
                &Settings::defaults(),
                GameMs(0),
                &Command::Join { name: "Lea".to_owned() },
            )
            .unwrap();
        furnish(&mut round.world, PlayerId(1), &worlds(scenario).unwrap());
        round
    }

    fn shown(round: &Round, window_key: &str) -> String {
        let viewer = Viewer {
            round,
            seat: PlayerId(1),
        };
        view(viewer, window_key, None).unwrap().to_string()
    }

    fn buttons(round: &Round, window_key: &str) -> Vec<(String, bool)> {
        let viewer = Viewer {
            round,
            seat: PlayerId(1),
        };
        let value = view(viewer, window_key, None).unwrap();
        let mut found = Vec::new();
        for section in value["sections"].as_array().unwrap() {
            for row in section["lines"].as_array().unwrap() {
                for pressed in row.get("buttons").and_then(Value::as_array).into_iter().flatten() {
                    found.push((
                        pressed["label"].as_str().unwrap().to_owned(),
                        pressed["enabled"].as_bool().unwrap(),
                    ));
                }
            }
        }
        found
    }

    #[test]
    fn numbers_read_the_german_way() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(960), "960");
        assert_eq!(grouped(1960), "1.960");
        assert_eq!(grouped(1_234_567), "1.234.567");
        assert_eq!(grouped(-4500), "-4.500");
    }

    #[test]
    fn window_keys_name_world_page_and_more() {
        assert_eq!(parse("world:aur:bauen"), Some(("aur", "bauen", None)));
        assert_eq!(
            parse("world:aur:ware:werkzeug"),
            Some(("aur", "ware", Some("werkzeug")))
        );
        assert_eq!(parse("world:aur"), None);
        assert_eq!(parse("boerse"), None);
    }

    #[test]
    fn building_shows_price_gain_and_energy() {
        let round = round("mine-ausbauen");
        let text = shown(&round, "world:aur:bauen");
        assert!(text.contains("Adamant-Tiefbohrung St. 12"), "{text}");
        assert!(
            text.contains("St. 13: 5.340 Adamant, 2.669 Psikristall · +10.800 Adamant/h · bezahlbar"),
            "{text}"
        );
        assert!(text.contains("Energie 720 von 336 gebraucht"), "{text}");
        assert!(
            text.contains("2 von 5 Werkplätzen belegt · 3 Werkplätze frei"),
            "{text}"
        );
        assert!(text.contains("+40 Energie"), "{text}");
        assert!(text.contains("+40.000 Lager je Rohstoff"), "{text}");
        let pressed = buttons(&round, "world:aur:bauen");
        assert_eq!(pressed[0], ("Ausbauen".to_owned(), true));
        assert!(pressed.contains(&("Nahrung".to_owned(), true)));
        assert!(
            !pressed.iter().any(|(label, _)| label == "Sternenwein"),
            "no wine on a temperate world"
        );
        assert!(shown(&round, "world:aur:ueber").contains("Reicht für alle Förderer"));
    }

    #[test]
    fn short_energy_names_the_cure() {
        let round = round("energie");
        let text = shown(&round, "world:aur:ueber");
        assert!(text.contains("Energie 480 von 1.960"), "{text}");
        assert!(text.contains("gedrosselt mit 244 ‰"), "{text}");
        assert!(text.contains("Abhilfe: Sonnenkathedrale ausbauen"), "{text}");
        assert!(buttons(&round, "world:aur:ueber").contains(&("Sonnenkathedrale ausbauen".to_owned(), true)));
        let found = notices(&round, PlayerId(1));
        assert!(
            found
                .iter()
                .any(|notice| notice.title == "Aurelia: Energie 480 von 1.960")
        );
    }

    #[test]
    fn a_missing_good_leads_to_its_window() {
        let round = round("ware-fehlt");
        let text = shown(&round, "world:aur:bauen");
        assert!(text.contains("Werkzeug: 7.200/h zu wenig"), "{text}");
        assert!(text.contains("Stahlplatten + Treibstoffzellen › Werkzeug"), "{text}");
        assert!(buttons(&round, "world:aur:bauen").contains(&("Werkzeug fehlt".to_owned(), true)));
        let good = shown(&round, "world:aur:ware:werkzeug");
        assert!(
            good.contains("Auf Aurelia fehlen noch 7.200 Werkzeug je Stunde"),
            "{good}"
        );
        assert!(
            good.contains("Entsteht aus Stahlplatten und Treibstoffzellen in der Manufaktur"),
            "{good}"
        );
        assert!(good.contains("WELT FÜR WELT"), "{good}");
        assert!(good.contains("Bürger"), "{good}");
        assert!(
            good.contains("Kestrel: 120 auf Lager") || good.contains("Kestrel: 0 auf Lager"),
            "{good}"
        );
        assert!(buttons(&round, "world:aur:ware:werkzeug").contains(&("Manufaktur bauen".to_owned(), true)));
        let found = notices(&round, PlayerId(1));
        assert!(found.iter().any(|notice| notice.title == "Aurelia braucht Werkzeug"));
        assert!(shown(&round, "world:aur:ware:nahrung").contains("ohne Vorprodukt"));
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        assert_eq!(view(viewer, "world:aur:ware:gold", None), None);
        assert_eq!(view(viewer, "world:aur:karte", None), None);
        assert_eq!(view(viewer, "world:xyz:bauen", None), None);
    }

    #[test]
    fn a_full_store_counts_down() {
        let round = round("lager-voll");
        let text = shown(&round, "world:kes:ueber");
        assert!(text.contains("Promethium 58.800 / 60.000"), "{text}");
        assert!(text.contains("läuft voll: noch 2 Min"), "{text}");
        assert!(buttons(&round, "world:kes:ueber").contains(&("Gewölbe ausbauen".to_owned(), true)));
        let found = notices(&round, PlayerId(1));
        assert!(
            found
                .iter()
                .any(|notice| notice.title == "Kestrel: Promethium-Lager läuft voll")
        );
    }

    #[test]
    fn the_menu_lists_the_worlds_capital_first() {
        let round = round("lager-voll");
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let list = view(viewer, "welten", None).unwrap();
        let rows = list["worlds"].as_array().unwrap();
        assert_eq!(rows[0]["name"], "Aurelia");
        assert_eq!(rows[0]["capital"], true);
        let kestrel = rows.iter().find(|listed| listed["name"] == "Kestrel").unwrap();
        assert_eq!(kestrel["alert"]["title"], "Lager voll");
        assert_eq!(kestrel["alert"]["tab"], "ueber");
        let menu: Vec<&str> = list["menu"]
            .as_array()
            .unwrap()
            .iter()
            .map(|listed| listed["name"].as_str().unwrap())
            .collect();
        assert_eq!(menu, vec!["Aurelia", "Kestrel"], "Nox has nothing to say");
        let energy = round_alerts("energie");
        assert_eq!(energy, Some("Energie fehlt".to_owned()));
        assert_eq!(round_alerts("ware-fehlt"), Some("Werkzeug fehlt".to_owned()));
        assert_eq!(round_alerts("mine-ausbauen"), None);
    }

    fn round_alerts(scenario: &str) -> Option<String> {
        let round = round(scenario);
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let list = view(viewer, "welten", None).unwrap();
        list["worlds"][0]["alert"]["title"].as_str().map(str::to_owned)
    }

    #[test]
    fn actions_become_commands() {
        let round = round("werkstatt-bauen");
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let place = round.world.universe.by_handle(PlayerId(1), "aur").unwrap();
        let act = |name: &'static str, argument: &'static str| Action {
            window: "world:aur:bauen",
            name,
            argument,
        };
        assert_eq!(
            action(viewer, act(RAISE, "gewoelbe")),
            Some(Ok(Command::Raise {
                player: PlayerId(1),
                world: place,
                facility: Facility::Vault
            }))
        );
        assert_eq!(
            action(viewer, act(WORKSHOP, "werkzeug")),
            Some(Ok(Command::PlaceWorkshop {
                player: PlayerId(1),
                world: place,
                good: Good::Tools
            }))
        );
        assert_eq!(
            action(viewer, act(CLEAR, "nahrung")),
            Some(Ok(Command::ClearWorkshop {
                player: PlayerId(1),
                world: place,
                good: Good::Food
            }))
        );
        assert_eq!(
            action(viewer, act(RAISE, "turm")),
            Some(Err("Unbekannter Bau: turm".to_owned()))
        );
        assert_eq!(
            action(viewer, act(WORKSHOP, "gold")),
            Some(Err("Unbekannte Ware: gold".to_owned()))
        );
        assert_eq!(action(viewer, act("tanzen", "")), None);
        let elsewhere = Action {
            window: "world:zzz:bauen",
            name: RAISE,
            argument: "gewoelbe",
        };
        assert_eq!(
            action(viewer, elsewhere),
            Some(Err("Diese Welt gehört dir nicht".to_owned()))
        );
        let foreign = Action {
            window: "boerse",
            name: RAISE,
            argument: "gewoelbe",
        };
        assert_eq!(action(viewer, foreign), None);
        let text = shown(&round, "world:aur:bauen");
        assert!(text.contains("Hydrokultur (Nahrung)"), "{text}");
    }
}
