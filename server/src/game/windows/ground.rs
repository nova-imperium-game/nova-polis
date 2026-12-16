//! The windows of the ground war (okf/features/ground-war.md): `landkrieg`
//! (designs, armies, landings, battlefields), the tile field of a world
//! (`landkrieg:feld:<g:s:p>`) and the window before and after a battle
//! (`feldschlacht:<army>:<enemy>`). The texts are German; the frontend only
//! draws them.

use std::collections::BTreeMap;

use polis_core::chart::{ChartObject, Kind};
use polis_core::ground::marks;
use polis_core::ground::{
    Armour, Army, ArmyId, DesignId, Gear, GroundEvent, GroundOrder, Stance, Support, Tactic, Terrain, TroopClass,
    Weapon,
};
use polis_core::{Command, EventKind, Param, Place, PlayerId, World};
use serde_json::{Value, json};

use super::universe::grouped;
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{self, Notice, Sheet};

/// The window keys of the ground war.
pub const KEYS: &[&str] = &[OVERVIEW, "landkrieg:", "feldschlacht:"];

/// The window of the ground war.
const OVERVIEW: &str = "landkrieg";
/// The prefix of a battlefield.
const FIELD: &str = "landkrieg:feld:";
/// The prefix of a battle.
const BATTLE: &str = "feldschlacht:";
/// Make a design: `<class>:<weapon>:<armour>:<gear>/<name>`.
pub const DESIGN: &str = "lkentwurf";
/// Raise a regiment: `<design>/<world>[/<army>]`.
pub const RAISE: &str = "lkausheben";
/// Land an army: `<army>/<world>`.
pub const LAND: &str = "lklanden";
/// Move an army: `<army>/<tile>`.
pub const MARCH: &str = "lkzug";
/// Set the stance: `<army>/<stance>`.
pub const STANCE: &str = "lkhaltung";
/// Set the tactic: `<army>/<tactic>`.
pub const TACTIC: &str = "lktaktik";
/// Attack: `<tactic>:<support or kein>`.
pub const ATTACK: &str = "lkangriff";
/// No support in an attack.
const NO_SUPPORT: &str = "kein";
/// The separator of the arguments that hold a place (`g:s:p`).
const SLASH: char = '/';

/// The code of a terrain for the handles of the field (`data-terrain`).
fn terrain_code(terrain: Terrain) -> &'static str {
    match terrain {
        Terrain::Plain => "ebene",
        Terrain::Ruins => "ruinen",
        Terrain::Height => "hoehe",
        Terrain::Crater => "krater",
        Terrain::Suburb => "vorstadt",
        Terrain::Fortress => "festung",
        Terrain::Landing => "landezone",
    }
}

fn world_name(world: &World, place: Place) -> String {
    world
        .universe
        .planets
        .get(&place)
        .map_or_else(|| place.to_string(), |planet| planet.name.clone())
}

fn price_text(adamant: i64, psikristall: i64) -> String {
    format!("{} Adamant, {} Psikristall", grouped(adamant), grouped(psikristall))
}

fn army_name(world: &World, army: ArmyId) -> String {
    world
        .ground
        .armies
        .get(&army)
        .map_or_else(|| "Eine Armee".to_owned(), |troops| troops.name.clone())
}

/// What the eyes of `seat` see of an army.
fn army_view(world: &World, round: &Round, seat: PlayerId, id: ArmyId, troops: &Army) -> Value {
    let (settings, moment) = (&round.settings, round.game_time());
    let mine = troops.owner == Some(seat);
    let regiments: Vec<Value> = troops
        .regiments
        .iter()
        .filter_map(|regiment| {
            let design = world.ground.designs.get(&regiment.design)?;
            let full = design.stats(settings, moment).soldiers;
            Some(json!({
                "name": design.name,
                "class": design.class.label(),
                "men": regiment.soldiers,
                "full": full,
            }))
        })
        .collect();
    let mut shown = json!({
        "id": id.0,
        "name": troops.name,
        "mine": mine,
        "hex": troops.tile,
        "men": format!("{} Mann", grouped(troops.soldiers())),
        "strength": world.ground.strength(settings, moment, troops),
        "regiments": regiments,
        "tactic": troops.tactic.label(),
    });
    if mine {
        shown["steps"] = json!(troops.steps);
        shown["stance"] = json!(troops.stance.code());
        shown["acted"] = json!(troops.acted);
        shown["tacticCode"] = json!(troops.tactic.code());
        let reach: Vec<Value> = world
            .ground_reach(settings, moment, id)
            .into_iter()
            .map(|(tile, steps)| json!({ "hex": tile, "steps": steps }))
            .collect();
        shown["reach"] = json!(reach);
        let targets: Vec<Value> = world
            .ground_targets(settings, moment, id)
            .into_iter()
            .map(|enemy| json!({ "id": enemy.0, "window": format!("{BATTLE}{}:{}", id.0, enemy.0) }))
            .collect();
        shown["targets"] = json!(targets);
    }
    shown
}

fn overview(world: &World, round: &Round, seat: PlayerId) -> Value {
    let (settings, moment) = (&round.settings, round.game_time());
    let own_worlds: Vec<(Place, String)> = world
        .universe
        .worlds_of(seat)
        .map(|(place, planet)| (*place, planet.name.clone()))
        .collect();
    let armies: Vec<(ArmyId, &Army)> = world
        .ground
        .armies
        .iter()
        .filter(|(_, troops)| troops.owner == Some(seat))
        .map(|(id, troops)| (*id, troops))
        .collect();
    let limit = settings.value(Param::GroundArmyRegimentsMax, moment);
    let designs: Vec<Value> = world
        .ground
        .designs
        .iter()
        .filter(|(_, design)| design.owner == Some(seat))
        .map(|(id, design)| {
            let stats = design.stats(settings, moment);
            let mut raise = Vec::new();
            for (place, name) in &own_worlds {
                let affords = world
                    .universe
                    .planets
                    .get(place)
                    .is_some_and(|planet| planet.affords(stats.price));
                raise.push(json!({
                    "label": format!("{} auf {name} ausheben", design.name),
                    "argument": format!("{}{SLASH}{place}", id.0),
                    "enabled": affords,
                }));
                for (army, troops) in armies.iter().filter(|(_, troops)| troops.world == *place) {
                    let room = i64::try_from(troops.regiments.len()).unwrap_or(i64::MAX) < limit;
                    raise.push(json!({
                        "label": format!("{} in {} auf {name}", design.name, troops.name),
                        "argument": format!("{}{SLASH}{place}{SLASH}{}", id.0, army.0),
                        "enabled": affords && room,
                    }));
                }
            }
            json!({
                "id": id.0,
                "name": design.name,
                "parts": format!(
                    "{} · {} · {} · {}",
                    design.class.label(),
                    design.weapon.label(),
                    design.armour.label(),
                    design.gear.label()
                ),
                "price": format!("{} · {} Mann", price_text(stats.price.adamant, stats.price.psikristall), stats.soldiers),
                "raise": raise,
            })
        })
        .collect();
    let shown_targets = usize::try_from(settings.value(Param::GroundTargetsShown, moment)).unwrap_or(usize::MAX);
    let targets: Vec<Place> = world.landing_targets(seat).into_iter().take(shown_targets).collect();
    let army_rows: Vec<Value> = armies
        .iter()
        .map(|(id, troops)| army_row(world, round, seat, (*id, troops), &targets))
        .collect();
    let fronts: Vec<Value> = world
        .ground
        .fronts
        .iter()
        .filter(|(place, _)| {
            world
                .ground
                .on_field(**place)
                .any(|(_, troops, _)| troops.owner == Some(seat))
                || world.universe.planets.get(place).and_then(|planet| planet.owner) == Some(seat)
        })
        .map(|(place, front)| {
            json!({
                "text": format!("Feldzug um {}, Zug {}", world_name(world, *place), front.turn),
                "window": format!("{FIELD}{place}"),
            })
        })
        .collect();
    let reports: Vec<String> = own_reports(world, seat)
        .into_iter()
        .map(|(_, report)| report.text.clone())
        .collect();
    json!({
        "title": "Bodenkrieg",
        "designs": designs,
        "armies": army_rows,
        "fronts": fronts,
        "reports": reports,
        "builder": builder(round, seat),
    })
}

/// One own army in the window `landkrieg`, with its landings when in garrison.
fn army_row(world: &World, round: &Round, seat: PlayerId, (id, troops): (ArmyId, &Army), targets: &[Place]) -> Value {
    let fuel = round.value(Param::GroundLandingPromethium);
    let mut shown = army_view(world, round, seat, id, troops);
    let place = world_name(world, troops.world);
    if troops.tile.is_some() {
        shown["status"] = json!(format!("im Feld auf {place}, noch {} Schritte", troops.steps));
        shown["field"] = json!(format!("{FIELD}{}", troops.world));
    } else {
        shown["status"] = json!(format!("in Garnison auf {place}"));
        let cost = fuel.saturating_mul(i64::try_from(troops.regiments.len()).unwrap_or(i64::MAX));
        let stock = world
            .universe
            .planets
            .get(&troops.world)
            .map_or(0, |planet| planet.stock_of(polis_core::Good::Promethium));
        let landings: Vec<Value> = targets
            .iter()
            .map(|target| {
                let lord = world.universe.planets.get(target).and_then(|planet| planet.owner);
                json!({
                    "label": format!("Auf {} landen", world_name(world, *target)),
                    "argument": format!("{}{SLASH}{target}", id.0),
                    "note": match lord {
                        Some(other) => format!("Welt von {}", round.name_of(other)),
                        None => "ohne Herrn, eine Miliz verteidigt".to_owned(),
                    },
                    "enabled": stock >= cost,
                })
            })
            .collect();
        shown["landing"] = json!(landings);
        shown["fuel"] = json!(format!(
            "Transport: {} Promethium ({} je Regiment), {} auf {place}",
            grouped(cost),
            grouped(fuel),
            grouped(stock)
        ));
    }
    shown
}

/// The construction kit: the parts and the price of every combination.
fn builder(round: &Round, seat: PlayerId) -> Value {
    let (settings, moment) = (&round.settings, round.game_time());
    let mut prices = BTreeMap::new();
    for class in TroopClass::ALL {
        for weapon in Weapon::ALL {
            for armour in Armour::ALL {
                for gear in Gear::ALL {
                    let design = polis_core::ground::Design {
                        owner: Some(seat),
                        name: String::new(),
                        class: *class,
                        weapon: *weapon,
                        armour: *armour,
                        gear: *gear,
                    };
                    let stats = design.stats(settings, moment);
                    prices.insert(
                        format!("{}:{}:{}:{}", class.code(), weapon.code(), armour.code(), gear.code()),
                        format!(
                            "Kosten: {} · {} Mann",
                            price_text(stats.price.adamant, stats.price.psikristall),
                            stats.soldiers
                        ),
                    );
                }
            }
        }
    }
    let choices = |items: Vec<(&str, &str)>| -> Vec<Value> {
        items
            .into_iter()
            .map(|(code, label)| json!({ "code": code, "label": label }))
            .collect()
    };
    json!({
        "classes": choices(TroopClass::ALL.iter().map(|class| (class.code(), class.label())).collect()),
        "weapons": choices(Weapon::ALL.iter().map(|part| (part.code(), part.label())).collect()),
        "armours": choices(Armour::ALL.iter().map(|part| (part.code(), part.label())).collect()),
        "gears": choices(Gear::ALL.iter().map(|part| (part.code(), part.label())).collect()),
        "prices": prices,
        "nameMax": settings.value(Param::GroundNameMaxChars, moment),
    })
}

/// The reports of battles `seat` fought in, newest first, at most one per world.
fn own_reports(world: &World, seat: PlayerId) -> Vec<(Place, &polis_core::ground::Report)> {
    let mut found: Vec<(Place, &polis_core::ground::Report)> = world
        .ground
        .reports
        .iter()
        .filter_map(|(place, reports)| {
            reports
                .iter()
                .rev()
                .find(|report| report.attacker.1 == Some(seat) || report.defender.1 == Some(seat))
                .map(|report| (*place, report))
        })
        .collect();
    found.sort_by_key(|entry| std::cmp::Reverse(entry.1.happened));
    found
}

fn field_view(world: &World, round: &Round, seat: PlayerId, place: Place) -> Value {
    let (settings, moment) = (&round.settings, round.game_time());
    let name = world_name(world, place);
    let lord = world.universe.planets.get(&place).and_then(|planet| planet.owner);
    let reports: Vec<String> = world.ground.reports.get(&place).map_or_else(Vec::new, |reports| {
        reports.iter().rev().map(|report| report.text.clone()).collect()
    });
    let Some(front) = world.ground.fronts.get(&place) else {
        let status = if lord == Some(seat) {
            format!("Die Festung ist gefallen oder gehalten. {name} gehört dir.")
        } else {
            format!("Auf {name} wird nicht gekämpft.")
        };
        return json!({ "title": format!("Feldzug um {name}"), "open": false, "status": status, "reports": reports });
    };
    let hexes: Vec<Value> = front
        .field
        .hexes()
        .map(|tile| {
            let terrain = front.field.terrain(tile);
            json!({ "hex": tile, "terrain": terrain_code(terrain), "label": terrain.label(), "effect": terrain.effect() })
        })
        .collect();
    let armies: Vec<Value> = world
        .ground
        .on_field(place)
        .map(|(id, troops, _)| army_view(world, round, seat, id, troops))
        .collect();
    let left = notices::left_label(front.next_turn(settings).0 - moment.0);
    json!({
        "title": format!("Feldzug um {name}"),
        "open": true,
        "status": format!(
            "Feldzug um {name}, Zug {}, {} Befehlspunkte, nächster Zug {left}",
            front.turn,
            front.points_left(settings, moment, seat)
        ),
        "lord": lord.map(|other| round.name_of(other)),
        "width": front.field.width,
        "height": front.field.height(),
        "hexes": hexes,
        "armies": armies,
        "stances": Stance::ALL.iter().map(|stance| json!({
            "code": stance.code(),
            "label": stance.label(),
            "steps": stance.steps(settings, moment),
        })).collect::<Vec<_>>(),
        "tactics": Tactic::ALL.iter().map(|tactic| json!({
            "code": tactic.code(),
            "label": tactic.label(),
            "effect": tactic.effect(),
        })).collect::<Vec<_>>(),
        "reports": reports,
    })
}

/// The outcome `tactic` would bring, played on a copy of the world.
fn forecast(world: &World, round: &Round, seat: PlayerId, army: ArmyId, enemy: ArmyId, tactic: Tactic) -> String {
    let mut copy = world.clone();
    let order = Command::Ground(GroundOrder::Attack {
        player: seat,
        army,
        target: enemy,
        tactic,
        support: None,
    });
    let Ok(events) = copy.apply(&round.settings, round.game_time(), &order) else {
        return "nicht möglich".to_owned();
    };
    events
        .iter()
        .find_map(|event| match &event.kind {
            EventKind::Ground(GroundEvent::BattleFought {
                attacker_won,
                attacker_lost,
                defender_lost,
                ..
            }) => Some(format!(
                "{}: {} Mann eigene Verluste, {} beim Gegner",
                if *attacker_won { "Sieg" } else { "Niederlage" },
                grouped(*attacker_lost),
                grouped(*defender_lost)
            )),
            _ => None,
        })
        .unwrap_or_else(|| "nicht möglich".to_owned())
}

fn battle_view(world: &World, round: &Round, seat: PlayerId, army: ArmyId, enemy: ArmyId) -> Option<Value> {
    let (settings, moment) = (&round.settings, round.game_time());
    let title = format!("Schlacht: {} gegen {}", army_name(world, army), army_name(world, enemy));
    let possible = world.ground_targets(settings, moment, army).contains(&enemy)
        && world
            .ground
            .armies
            .get(&army)
            .is_some_and(|troops| troops.owner == Some(seat));
    let report = world
        .ground
        .reports
        .values()
        .flatten()
        .filter(|report| report.attacker.0 == army && report.defender.0 == enemy)
        .max_by_key(|report| report.happened)
        .map(|report| report.text.clone());
    if !possible {
        return Some(json!({ "title": title, "possible": false, "report": report }));
    }
    let mine = world.ground.armies.get(&army)?;
    let other = world.ground.armies.get(&enemy)?;
    let front = world.ground.fronts.get(&mine.world)?;
    let terrain = front.field.terrain(other.tile?);
    let strength = |troops: &Army| world.ground.strength(settings, moment, troops);
    let options: Vec<Value> = Tactic::ALL
        .iter()
        .map(|tactic| {
            json!({
                "code": tactic.code(),
                "label": tactic.label(),
                "effect": tactic.effect(),
                "forecast": forecast(world, round, seat, army, enemy, *tactic),
            })
        })
        .collect();
    let left = front.points_left(settings, moment, seat);
    let supports: Vec<Value> = std::iter::once(json!({ "code": NO_SUPPORT, "label": "Ohne Hilfe", "enabled": true }))
        .chain(Support::ALL.iter().map(|support| {
            let points = support.points(settings, moment);
            json!({
                "code": support.code(),
                "label": format!("Mit {} ({points} Befehlspunkte)", support.label()),
                "enabled": points <= left,
            })
        }))
        .collect();
    Some(json!({
        "title": title,
        "possible": true,
        "balance": format!(
            "{} ({}, Stärke {}) gegen {} ({}, Stärke {})",
            mine.name,
            format!("{} Mann", grouped(mine.soldiers())),
            strength(mine),
            other.name,
            format!("{} Mann", grouped(other.soldiers())),
            strength(other)
        ),
        "terrain": format!("Gelände: {}. {}", terrain.label(), terrain.effect()),
        "recon": format!("Auspex: {}", other.tactic.label()),
        "points": format!("{left} Befehlspunkte in diesem Zug"),
        "options": options,
        "supports": supports,
        "report": report,
    }))
}

/// What a window of the ground war shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let world = viewer.round.world_now();
    if window_key == OVERVIEW {
        return Some(overview(&world, viewer.round, viewer.seat));
    }
    if let Some(place) = window_key.strip_prefix(FIELD) {
        return Some(field_view(&world, viewer.round, viewer.seat, place.parse().ok()?));
    }
    let (army, enemy) = window_key.strip_prefix(BATTLE)?.split_once(':')?;
    battle_view(
        &world,
        viewer.round,
        viewer.seat,
        ArmyId(army.parse().ok()?),
        ArmyId(enemy.parse().ok()?),
    )
}

fn number<T: std::str::FromStr>(text: Option<&str>) -> Result<T, String> {
    text.and_then(|part| part.parse().ok())
        .ok_or_else(|| "Unvollständige Angabe".to_owned())
}

fn order(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<GroundOrder, String>> {
    let player = viewer.seat;
    let mut parts = action.argument.split(SLASH);
    let first = parts.next();
    let second = parts.next();
    Some(match action.name {
        DESIGN => {
            let (codes, name) = action.argument.split_once(SLASH).unwrap_or((action.argument, ""));
            let codes: Vec<&str> = codes.split(':').collect();
            let picked = match codes.as_slice() {
                [class, weapon, armour, gear] => (
                    TroopClass::from_code(class),
                    Weapon::ALL.iter().copied().find(|part| part.code() == *weapon),
                    Armour::ALL.iter().copied().find(|part| part.code() == *armour),
                    Gear::ALL.iter().copied().find(|part| part.code() == *gear),
                ),
                _ => (None, None, None, None),
            };
            match picked {
                (Some(class), Some(weapon), Some(armour), Some(gear)) => Ok(GroundOrder::Design {
                    player,
                    name: name.to_owned(),
                    class,
                    weapon,
                    armour,
                    gear,
                }),
                _ => Err("Unbekannter Bauteil".to_owned()),
            }
        }
        RAISE => (|| {
            Ok(GroundOrder::Raise {
                player,
                design: DesignId(number(first)?),
                world: number(second)?,
                army: parts.next().map(|army| number(Some(army)).map(ArmyId)).transpose()?,
            })
        })(),
        LAND => (|| {
            Ok(GroundOrder::Land {
                player,
                army: ArmyId(number(first)?),
                target: number(second)?,
            })
        })(),
        MARCH => (|| {
            Ok(GroundOrder::March {
                player,
                army: ArmyId(number(first)?),
                tile: number(second)?,
            })
        })(),
        STANCE => (|| {
            Ok(GroundOrder::SetStance {
                player,
                army: ArmyId(number(first)?),
                stance: second.and_then(Stance::from_code).ok_or("Unbekannte Haltung")?,
            })
        })(),
        TACTIC => (|| {
            Ok(GroundOrder::SetTactic {
                player,
                army: ArmyId(number(first)?),
                tactic: second.and_then(Tactic::from_code).ok_or("Unbekannte Taktik")?,
            })
        })(),
        ATTACK => (|| {
            let (army, enemy) = action
                .window
                .strip_prefix(BATTLE)
                .and_then(|pair| pair.split_once(':'))
                .ok_or("Keine Schlacht")?;
            let (tactic, support) = action.argument.split_once(':').unwrap_or((action.argument, NO_SUPPORT));
            Ok(GroundOrder::Attack {
                player,
                army: ArmyId(number(Some(army))?),
                target: ArmyId(number(Some(enemy))?),
                tactic: Tactic::from_code(tactic).ok_or("Unbekannte Taktik")?,
                support: if support == NO_SUPPORT {
                    None
                } else {
                    Some(Support::from_code(support).ok_or("Unbekannte Hilfe")?)
                },
            })
        })(),
        _ => return None,
    })
}

/// The command of an action in a window of the ground war.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    order(viewer, action).map(|result| result.map(Command::Ground))
}

/// The part of the ground war in the window `auswahl` for the mark of a
/// front: the state of the campaign and the way onto the battlefield.
#[must_use]
pub fn selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    if object.kind != Kind::Mark(marks::FRONT.to_owned()) {
        return None;
    }
    let place = marks::place_of(&object.path)?;
    let world = viewer.round.world_now();
    let front = world.ground.fronts.get(&place)?;
    let (settings, moment) = (&viewer.round.settings, viewer.round.game_time());
    let (mine, others) = world
        .ground
        .on_field(place)
        .fold((0, 0), |(mine, others), (_, troops, _)| {
            if troops.owner == Some(viewer.seat) {
                (mine + 1, others)
            } else {
                (mine, others + 1)
            }
        });
    Some(json!({
        "title": format!("Feldzug um {}", world_name(&world, place)),
        "lines": [
            format!("Zug {}, {} Befehlspunkte", front.turn, front.points_left(settings, moment, viewer.seat)),
            format!("Eigene Armeen: {mine}, fremde Armeen: {others}"),
        ],
        "actions": [{ "n": "open", "a": format!("{FIELD}{place}"), "label": "Schlachtfeld öffnen" }],
    }))
}

/// The notices of the ground war: an enemy landed on an own world (a
/// decision), and the newest battle report per world.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    // Fronts and reports change only by commands, never by the clock: the
    // stored world tells them without the copy of `world_now`.
    let world = &round.world;
    let mut found = Vec::new();
    for place in world.ground.fronts.keys() {
        let lord = world.universe.planets.get(place).and_then(|planet| planet.owner);
        let invaded = world.ground.on_field(*place).any(|(_, troops, _)| troops.owner != lord);
        if lord == Some(seat) && invaded {
            let name = world_name(world, *place);
            found.push(Notice {
                key: format!("landung:{place}"),
                sheet: Sheet::Needs,
                decision: true,
                urgent: true,
                title: format!("Landung auf {name}"),
                stake: format!("Sonst: fällt die Festung, gehört {name} dem Angreifer."),
                deadline: None,
                happened: None,
                window: Some(format!("{FIELD}{place}")),
                category: Some("Bodenkrieg".to_owned()),
                ..Notice::default()
            });
        }
    }
    for (place, report) in own_reports(world, seat) {
        found.push(Notice {
            key: format!("schlacht:{place}:{}", report.happened.0),
            sheet: Sheet::Reports,
            decision: false,
            urgent: false,
            title: format!("Schlacht auf {}", world_name(world, place)),
            stake: report.text.clone(),
            deadline: None,
            happened: Some(report.happened),
            window: Some(format!("{FIELD}{place}")),
            category: Some("Kampf".to_owned()),
            ..Notice::default()
        });
    }
    found
}

/// The sentence of a ground event for the log and the feed.
#[must_use]
pub fn describe(round: &Round, event: &GroundEvent) -> String {
    let world = &round.world;
    let name = |player: PlayerId| round.name_of(player);
    match event {
        GroundEvent::Designed {
            player, name: design, ..
        } => format!("{} entwirft das Regiment {design}", name(*player)),
        GroundEvent::RegimentRaised {
            player,
            world: place,
            army,
            price,
            ..
        } => format!(
            "{} hebt auf {} ein Regiment für {} aus ({})",
            name(*player),
            world_name(world, *place),
            army_name(world, *army),
            price_text(price.adamant, price.psikristall)
        ),
        GroundEvent::FrontOpened { world: place, .. } => {
            format!("Das Schlachtfeld von {} öffnet sich", world_name(world, *place))
        }
        GroundEvent::Landed {
            player,
            army,
            world: place,
            promethium,
            ..
        } => format!(
            "{} landet auf {} ({}, {} Promethium)",
            name(*player),
            world_name(world, *place),
            army_name(world, *army),
            grouped(*promethium)
        ),
        GroundEvent::Marched {
            player,
            army,
            onto,
            steps,
            ..
        } => {
            format!(
                "{} zieht {} auf Feld {onto} ({steps} Schritte)",
                name(*player),
                army_name(world, *army)
            )
        }
        GroundEvent::StanceSet { player, army, stance } => {
            format!(
                "{}: {} geht in {}",
                name(*player),
                army_name(world, *army),
                stance.label()
            )
        }
        GroundEvent::TacticSet { player, army, tactic } => {
            format!(
                "{}: {} antwortet mit {}",
                name(*player),
                army_name(world, *army),
                tactic.label()
            )
        }
        GroundEvent::BattleFought {
            world: place,
            attacker,
            defender,
            tactic,
            attacker_won,
            attacker_lost,
            defender_lost,
            ..
        } => format!(
            "Schlacht auf {}: {} greift {} an ({}), {}; Verluste {} gegen {}",
            world_name(world, *place),
            army_name(world, *attacker),
            army_name(world, *defender),
            tactic.label(),
            if *attacker_won { "Sieg" } else { "abgeschlagen" },
            grouped(*attacker_lost),
            grouped(*defender_lost)
        ),
        GroundEvent::Retreated { army, tile } => format!("{} weicht auf Feld {tile} aus", army_name(world, *army)),
        GroundEvent::Destroyed { army } => format!("Armee {} ist aufgerieben", army.0),
        GroundEvent::WorldTaken {
            player, world: place, ..
        } => {
            format!(
                "{} nimmt die Festung: {} gehört jetzt {}",
                name(*player),
                world_name(world, *place),
                name(*player)
            )
        }
        GroundEvent::FrontClosed { world: place } => {
            format!("Auf {} wird nicht mehr gekämpft", world_name(world, *place))
        }
    }
}

/// The player of a ground event, if one acted.
#[must_use]
pub fn actor(event: &GroundEvent) -> Option<PlayerId> {
    match event {
        GroundEvent::Designed { player, .. }
        | GroundEvent::RegimentRaised { player, .. }
        | GroundEvent::Landed { player, .. }
        | GroundEvent::Marched { player, .. }
        | GroundEvent::StanceSet { player, .. }
        | GroundEvent::TacticSet { player, .. }
        | GroundEvent::WorldTaken { player, .. } => Some(*player),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use polis_core::{Event, GameMs, Good, Settings};

    use super::*;

    const LEA: PlayerId = PlayerId(1);
    const TOM: PlayerId = PlayerId(2);
    const PLENTY: i64 = 10_000_000;

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Tom"] {
            round
                .world
                .apply(
                    &Settings::defaults(),
                    GameMs(0),
                    &Command::Join { name: name.to_owned() },
                )
                .unwrap();
        }
        for seat in [LEA, TOM] {
            let capital = round.world.players[&seat].capital.unwrap();
            let stock = &mut round.world.universe.planets.get_mut(&capital).unwrap().stock;
            for good in [Good::Adamant, Good::Psikristall, Good::Promethium] {
                stock.insert(good, PLENTY);
            }
        }
        round
    }

    fn act(round: &mut Round, seat: PlayerId, window: &str, name: &str, argument: &str) -> Vec<Event> {
        let viewer = Viewer { round, seat };
        let command = action(viewer, Action { window, name, argument }).unwrap().unwrap();
        let settings = round.settings.clone();
        round.world.apply(&settings, GameMs(0), &command).unwrap()
    }

    fn parsed(round: &Round, window: &str, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(Viewer { round, seat: LEA }, Action { window, name, argument })
    }

    fn shown(round: &Round, seat: PlayerId, window_key: &str) -> Value {
        view(Viewer { round, seat }, window_key, None).unwrap()
    }

    fn army_of(events: &[Event]) -> ArmyId {
        events
            .iter()
            .find_map(|event| match &event.kind {
                EventKind::Ground(GroundEvent::RegimentRaised { army, .. }) => Some(*army),
                _ => None,
            })
            .unwrap()
    }

    /// Lea designs a line regiment and raises an army of `regiments` on her capital.
    fn armed(round: &mut Round, seat: PlayerId, regiments: usize) -> (Place, ArmyId) {
        act(round, seat, OVERVIEW, DESIGN, "inf:std:std:banner/Linie");
        let design = *round
            .world
            .ground
            .designs
            .iter()
            .rev()
            .find(|(_, design)| design.owner == Some(seat))
            .unwrap()
            .0;
        let capital = round.world.players[&seat].capital.unwrap();
        let army = army_of(&act(round, seat, OVERVIEW, RAISE, &format!("{}/{capital}", design.0)));
        for _ in 1..regiments {
            act(
                round,
                seat,
                OVERVIEW,
                RAISE,
                &format!("{}/{capital}/{}", design.0, army.0),
            );
        }
        (capital, army)
    }

    fn militia_of(round: &Round, place: Place) -> ArmyId {
        round
            .world
            .ground
            .on_field(place)
            .find(|(_, troops, _)| troops.owner.is_none())
            .unwrap()
            .0
    }

    /// Lea's army stands next to the militia with fresh steps.
    fn face_to_face(round: &mut Round, army: ArmyId, enemy: ArmyId) {
        let place = round.world.ground.armies[&enemy].world;
        let field = round.world.ground.fronts[&place].field.clone();
        let taken = round.world.ground.occupied(place);
        let beside = field
            .neighbours(round.world.ground.armies[&enemy].tile.unwrap())
            .into_iter()
            .find(|tile| !taken.contains(tile) && field.terrain(*tile) != Terrain::Crater)
            .unwrap();
        let troops = round.world.ground.armies.get_mut(&army).unwrap();
        troops.tile = Some(beside);
        troops.steps = 1;
        troops.acted = false;
    }

    #[test]
    fn every_terrain_has_a_code() {
        let codes: Vec<&str> = [
            Terrain::Plain,
            Terrain::Ruins,
            Terrain::Height,
            Terrain::Crater,
            Terrain::Suburb,
            Terrain::Fortress,
            Terrain::Landing,
        ]
        .into_iter()
        .map(terrain_code)
        .collect();
        assert_eq!(
            codes,
            ["ebene", "ruinen", "hoehe", "krater", "vorstadt", "festung", "landezone"]
        );
    }

    #[test]
    fn the_overview_offers_the_construction_kit() {
        let round = round();
        let value = shown(&round, LEA, OVERVIEW);
        assert_eq!(value["title"], "Bodenkrieg");
        assert_eq!(value["designs"].as_array().unwrap().len(), 0);
        let prices = value["builder"]["prices"].as_object().unwrap();
        assert_eq!(prices.len(), 135);
        assert!(prices["inf:std:std:banner"].as_str().unwrap().starts_with("Kosten: "));
        assert_eq!(value["builder"]["classes"].as_array().unwrap().len(), 5);
        assert_eq!(value["builder"]["nameMax"], 40);
    }

    #[test]
    fn a_design_is_raised_into_an_army_in_garrison() {
        let mut round = round();
        let (capital, army) = armed(&mut round, LEA, 2);
        let value = shown(&round, LEA, OVERVIEW);
        let design = &value["designs"][0];
        assert_eq!(design["name"], "Linie");
        assert_eq!(
            design["parts"],
            "Sturminfanterie · Standardwaffe · Standardpanzerung · Feldzeichen"
        );
        let raise = design["raise"].as_array().unwrap();
        assert!(raise.len() >= 2, "{raise:?}");
        assert!(raise.iter().all(|button| button["enabled"] == true));
        let row = &value["armies"][0];
        assert_eq!(row["id"], army.0);
        assert_eq!(row["mine"], true);
        assert_eq!(row["men"], "240 Mann");
        assert_eq!(row["regiments"].as_array().unwrap().len(), 2);
        assert_eq!(
            row["status"],
            format!("in Garnison auf {}", round.world.universe.planets[&capital].name)
        );
        assert!(
            row["fuel"]
                .as_str()
                .unwrap()
                .starts_with("Transport: 1.000 Promethium (500 je Regiment)")
        );
        let landings = row["landing"].as_array().unwrap();
        assert_ne!(landings.len(), 0);
        assert!(landings.iter().all(|landing| landing["enabled"] == true));
        assert_eq!(landings[0]["note"], "ohne Herrn, eine Miliz verteidigt");
        let other = shown(&round, TOM, OVERVIEW);
        assert_eq!(other["armies"].as_array().unwrap().len(), 0, "Tom sees no foreign army");
    }

    #[test]
    fn the_landing_opens_a_field_with_reach_and_stances() {
        let mut round = round();
        let (_, army) = armed(&mut round, LEA, 1);
        let target = round.world.landing_targets(LEA)[0];
        act(&mut round, LEA, OVERVIEW, LAND, &format!("{}/{target}", army.0));
        let landed = shown(&round, LEA, &format!("{FIELD}{target}"));
        let first = landed["armies"]
            .as_array()
            .unwrap()
            .iter()
            .find(|shown| shown["mine"] == true)
            .unwrap();
        assert_eq!(first["reach"].as_array().unwrap().len(), 0, "a landing uses the turn");
        let troops = round.world.ground.armies.get_mut(&army).unwrap();
        troops.steps = 3;
        troops.acted = false;
        let value = shown(&round, LEA, OVERVIEW);
        assert!(
            value["armies"][0]["status"]
                .as_str()
                .unwrap()
                .starts_with("im Feld auf ")
        );
        assert_eq!(value["armies"][0]["field"], format!("{FIELD}{target}"));
        assert_eq!(value["fronts"][0]["window"], format!("{FIELD}{target}"));
        assert!(value["fronts"][0]["text"].as_str().unwrap().ends_with(", Zug 1"));
        let field = shown(&round, LEA, &format!("{FIELD}{target}"));
        assert_eq!(field["open"], true);
        assert_eq!(field["hexes"].as_array().unwrap().len(), 63);
        assert_eq!(field["width"], 9);
        assert_eq!(field["height"], 7);
        assert!(field["status"].as_str().unwrap().contains("2 Befehlspunkte"));
        assert_eq!(field["stances"].as_array().unwrap().len(), 3);
        assert_eq!(field["tactics"].as_array().unwrap().len(), 4);
        let armies = field["armies"].as_array().unwrap();
        let mine = armies.iter().find(|shown| shown["mine"] == true).unwrap();
        assert_ne!(mine["reach"].as_array().unwrap().len(), 0);
        let militia = armies.iter().find(|shown| shown["mine"] == false).unwrap();
        assert!(militia.get("reach").is_none(), "no reach of foreign armies");
        act(
            &mut round,
            LEA,
            &format!("{FIELD}{target}"),
            STANCE,
            &format!("{}/eil", army.0),
        );
        act(
            &mut round,
            LEA,
            &format!("{FIELD}{target}"),
            TACTIC,
            &format!("{}/defensiv", army.0),
        );
        let tile = round
            .world
            .ground_reach(&round.settings, GameMs(0), army)
            .into_keys()
            .next()
            .unwrap();
        act(
            &mut round,
            LEA,
            &format!("{FIELD}{target}"),
            MARCH,
            &format!("{}/{tile}", army.0),
        );
        let troops = &round.world.ground.armies[&army];
        assert_eq!(troops.tile, Some(tile));
        assert_eq!(troops.stance, Stance::Forced);
        assert_eq!(troops.tactic, Tactic::Hold);
    }

    #[test]
    fn before_the_battle_the_window_forecasts_and_after_it_reports() {
        let mut round = round();
        let (_, army) = armed(&mut round, LEA, 8);
        let target = round.world.landing_targets(LEA)[0];
        act(&mut round, LEA, OVERVIEW, LAND, &format!("{}/{target}", army.0));
        let enemy = militia_of(&round, target);
        face_to_face(&mut round, army, enemy);
        let window = format!("{BATTLE}{}:{}", army.0, enemy.0);
        let value = shown(&round, LEA, &window);
        assert_eq!(value["possible"], true);
        assert!(value["balance"].as_str().unwrap().contains(" gegen "));
        assert!(value["terrain"].as_str().unwrap().starts_with("Gelände: "));
        assert!(value["recon"].as_str().unwrap().starts_with("Auspex: "));
        assert_eq!(value["points"], "2 Befehlspunkte in diesem Zug");
        let options = value["options"].as_array().unwrap();
        assert_eq!(options.len(), 4);
        assert!(options.iter().all(|option| {
            let text = option["forecast"].as_str().unwrap();
            text.starts_with("Sieg: ") || text.starts_with("Niederlage: ")
        }));
        let supports = value["supports"].as_array().unwrap();
        assert_eq!(supports.len(), 3);
        assert!(supports.iter().all(|support| support["enabled"] == true));
        let foreign = shown(&round, TOM, &window);
        assert_eq!(foreign["possible"], false, "not Tom's army");
        let events = act(&mut round, LEA, &window, ATTACK, "sturm:orbital");
        assert!(events.iter().any(|event| matches!(
            event.kind,
            EventKind::Ground(GroundEvent::BattleFought {
                support: Some(Support::Orbital),
                ..
            })
        )));
        for event in &events {
            if let EventKind::Ground(ground) = &event.kind {
                assert_ne!(describe(&round, ground), "");
            }
        }
        let after = shown(&round, LEA, &window);
        assert_eq!(after["possible"], false);
        assert!(after["report"].as_str().is_some());
        let notices = notices(&round, LEA);
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].sheet, Sheet::Reports);
        assert!(notices[0].title.starts_with("Schlacht auf "));
        let overview = shown(&round, LEA, OVERVIEW);
        assert_eq!(overview["reports"].as_array().unwrap().len(), 1);
        let field = shown(&round, LEA, &format!("{FIELD}{target}"));
        assert_eq!(field["reports"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn without_points_support_is_off_and_a_lost_cause_cannot_be_forecast() {
        let mut round = round();
        let (_, army) = armed(&mut round, LEA, 1);
        let target = round.world.landing_targets(LEA)[0];
        act(&mut round, LEA, OVERVIEW, LAND, &format!("{}/{target}", army.0));
        let enemy = militia_of(&round, target);
        face_to_face(&mut round, army, enemy);
        round.world.ground.fronts.get_mut(&target).unwrap().spent.insert(LEA, 2);
        let world = round.world_now();
        let value = battle_view(&world, &round, LEA, army, enemy).unwrap();
        assert!(
            value["supports"].as_array().unwrap()[1..]
                .iter()
                .all(|support| support["enabled"] == false)
        );
        assert_eq!(
            forecast(&world, &round, LEA, army, army, Tactic::Assault),
            "nicht möglich"
        );
    }

    #[test]
    fn a_world_without_battle_says_so() {
        let round = round();
        let capital = round.world.players[&LEA].capital.unwrap();
        let name = round.world.universe.planets[&capital].name.clone();
        let own = shown(&round, LEA, &format!("{FIELD}{capital}"));
        assert_eq!(own["open"], false);
        assert_eq!(
            own["status"],
            format!("Die Festung ist gefallen oder gehalten. {name} gehört dir.")
        );
        let foreign = shown(&round, TOM, &format!("{FIELD}{capital}"));
        assert_eq!(foreign["status"], format!("Auf {name} wird nicht gekämpft."));
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "landkrieg:feld:kaputt",
                None
            )
            .is_none()
        );
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "feldschlacht:1",
                None
            )
            .is_none()
        );
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "feldschlacht:x:1",
                None
            )
            .is_none()
        );
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "anderes",
                None
            )
            .is_none()
        );
        assert_eq!(
            world_name(
                &round.world,
                Place {
                    galaxy: 9,
                    system: 9,
                    position: 9
                }
            ),
            "9:9:9"
        );
        assert_eq!(army_name(&round.world, ArmyId(99)), "Eine Armee");
    }

    #[test]
    fn a_landing_on_an_own_world_needs_the_lord() {
        let mut round = round();
        let capital = round.world.players[&LEA].capital.unwrap();
        let colony = *round
            .world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| planet.owner.is_none() && place.system_ref() == capital.system_ref())
            .or_else(|| {
                round
                    .world
                    .universe
                    .planets
                    .iter()
                    .find(|(_, planet)| planet.owner.is_none())
            })
            .unwrap()
            .0;
        round.world.universe.grant(colony, Some(LEA));
        round.world.universe.reveal(TOM, colony.system_ref());
        let (_, army) = armed(&mut round, TOM, 2);
        act(&mut round, TOM, OVERVIEW, LAND, &format!("{}/{colony}", army.0));
        let found = notices(&round, LEA);
        assert_eq!(found.len(), 1);
        assert!(found[0].decision && found[0].urgent);
        assert_eq!(found[0].key, format!("landung:{colony}"));
        assert_eq!(found[0].window, Some(format!("{FIELD}{colony}")));
        assert_eq!(notices(&round, TOM).len(), 0);
        let overview = shown(&round, LEA, OVERVIEW);
        assert_eq!(
            overview["fronts"].as_array().unwrap().len(),
            1,
            "the lord sees the front"
        );
        let field = shown(&round, LEA, &format!("{FIELD}{colony}"));
        assert_eq!(field["lord"], "Lea");
        let landings = shown(&round, TOM, OVERVIEW);
        assert_eq!(
            landings["armies"][0]["landing"],
            Value::Null,
            "in the field, no landing"
        );
    }

    #[test]
    fn broken_actions_are_refused() {
        let round = round();
        let refused =
            |window: &str, name: &str, argument: &str| parsed(&round, window, name, argument).unwrap().unwrap_err();
        assert_eq!(refused(OVERVIEW, DESIGN, "inf:std:std/Linie"), "Unbekannter Bauteil");
        assert_eq!(
            refused(OVERVIEW, DESIGN, "xyz:std:std:banner/Linie"),
            "Unbekannter Bauteil"
        );
        assert_eq!(refused(OVERVIEW, RAISE, "1"), "Unvollständige Angabe");
        assert_eq!(refused(OVERVIEW, RAISE, "1/1:2:3/x"), "Unvollständige Angabe");
        assert_eq!(refused(OVERVIEW, LAND, "x/1:2:3"), "Unvollständige Angabe");
        assert_eq!(refused(OVERVIEW, MARCH, "1/x"), "Unvollständige Angabe");
        assert_eq!(refused(OVERVIEW, STANCE, "1/liegen"), "Unbekannte Haltung");
        assert_eq!(refused(OVERVIEW, TACTIC, "1/warten"), "Unbekannte Taktik");
        assert_eq!(refused(OVERVIEW, ATTACK, "sturm:kein"), "Keine Schlacht");
        assert_eq!(refused("feldschlacht:1:2", ATTACK, "tanz:kein"), "Unbekannte Taktik");
        assert_eq!(refused("feldschlacht:1:2", ATTACK, "sturm:gebet"), "Unbekannte Hilfe");
        assert_eq!(refused("feldschlacht:x:2", ATTACK, "sturm"), "Unvollständige Angabe");
        assert!(parsed(&round, OVERVIEW, "anderes", "").is_none());
        let plain = parsed(&round, "feldschlacht:1:2", ATTACK, "reichw").unwrap().unwrap();
        assert_eq!(
            plain,
            Command::Ground(GroundOrder::Attack {
                player: LEA,
                army: ArmyId(1),
                target: ArmyId(2),
                tactic: Tactic::Range,
                support: None,
            })
        );
        let smoke = parsed(&round, "feldschlacht:1:2", ATTACK, "flank:rauch")
            .unwrap()
            .unwrap();
        assert!(matches!(
            smoke,
            Command::Ground(GroundOrder::Attack {
                support: Some(Support::Smoke),
                ..
            })
        ));
    }

    #[test]
    fn every_event_reads_in_german_and_names_its_actor() {
        let mut round = round();
        let (capital, army) = armed(&mut round, LEA, 1);
        let name = round.world.universe.planets[&capital].name.clone();
        let cases = [
            (
                GroundEvent::Marched {
                    player: LEA,
                    army,
                    from: 0,
                    onto: 3,
                    steps: 2,
                },
                "Lea zieht 1. Armee auf Feld 3 (2 Schritte)".to_owned(),
                Some(LEA),
            ),
            (
                GroundEvent::StanceSet {
                    player: LEA,
                    army,
                    stance: Stance::Forced,
                },
                "Lea: 1. Armee geht in Eilmarsch".to_owned(),
                Some(LEA),
            ),
            (
                GroundEvent::TacticSet {
                    player: LEA,
                    army,
                    tactic: Tactic::Flank,
                },
                "Lea: 1. Armee antwortet mit Flankieren".to_owned(),
                Some(LEA),
            ),
            (
                GroundEvent::Retreated { army, tile: 4 },
                "1. Armee weicht auf Feld 4 aus".to_owned(),
                None,
            ),
            (
                GroundEvent::Destroyed { army: ArmyId(7) },
                "Armee 7 ist aufgerieben".to_owned(),
                None,
            ),
            (
                GroundEvent::WorldTaken {
                    player: LEA,
                    world: capital,
                    from: None,
                },
                format!("Lea nimmt die Festung: {name} gehört jetzt Lea"),
                Some(LEA),
            ),
            (
                GroundEvent::FrontClosed { world: capital },
                format!("Auf {name} wird nicht mehr gekämpft"),
                None,
            ),
            (
                GroundEvent::FrontOpened {
                    world: capital,
                    militia: None,
                },
                format!("Das Schlachtfeld von {name} öffnet sich"),
                None,
            ),
            (
                GroundEvent::BattleFought {
                    world: capital,
                    attacker: army,
                    defender: ArmyId(7),
                    tactic: Tactic::Assault,
                    answer: Tactic::Hold,
                    support: None,
                    attacker_won: false,
                    rounds: 3,
                    attacker_lost: 1200,
                    defender_lost: 40,
                },
                format!(
                    "Schlacht auf {name}: 1. Armee greift Eine Armee an (Sturmangriff), abgeschlagen; Verluste 1.200 gegen 40"
                ),
                None,
            ),
        ];
        for (event, text, player) in cases {
            assert_eq!(describe(&round, &event), text);
            assert_eq!(actor(&event), player);
        }
        let raised = act(&mut round, LEA, OVERVIEW, RAISE, &format!("1/{capital}/{}", army.0));
        let EventKind::Ground(event) = &raised[0].kind else {
            panic!()
        };
        assert!(describe(&round, event).starts_with(&format!("Lea hebt auf {name} ein Regiment für 1. Armee aus (")));
        assert_eq!(actor(event), Some(LEA));
    }

    #[test]
    fn the_mark_of_a_front_leads_onto_the_battlefield() {
        let mut round = round();
        let (_, army) = armed(&mut round, LEA, 1);
        let target = round.world.landing_targets(LEA)[0];
        act(&mut round, LEA, OVERVIEW, LAND, &format!("{}/{target}", army.0));
        let world = round.world_now();
        let mark = marks::fronts(&world, &round.settings, GameMs(0), Some(LEA)).remove(0);
        let part = selection(
            Viewer {
                round: &round,
                seat: LEA,
            },
            &mark,
        )
        .unwrap();
        let name = world_name(&world, target);
        assert_eq!(part["title"], format!("Feldzug um {name}"));
        assert_eq!(part["lines"][0], "Zug 1, 2 Befehlspunkte");
        assert_eq!(part["lines"][1], "Eigene Armeen: 1, fremde Armeen: 1");
        assert_eq!(part["actions"][0]["n"], "open");
        assert_eq!(part["actions"][0]["a"], format!("{FIELD}{target}"));
        let foreign = selection(
            Viewer {
                round: &round,
                seat: TOM,
            },
            &mark,
        )
        .unwrap();
        assert_eq!(foreign["lines"][1], "Eigene Armeen: 0, fremde Armeen: 2");
        let mut planet = mark.clone();
        planet.kind = Kind::Planet;
        assert!(
            selection(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &planet
            )
            .is_none()
        );
        let mut gone = mark;
        gone.path = marks::path_of(round.world.players[&LEA].capital.unwrap());
        assert!(
            selection(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &gone
            )
            .is_none(),
            "no front there"
        );
        gone.path = "kaputt".to_owned();
        assert!(
            selection(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &gone
            )
            .is_none()
        );
    }
}
