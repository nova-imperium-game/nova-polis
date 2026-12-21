//! The windows of politics (okf/features/politics.md): „Hof und Politik“
//! with its tabs Lage, Gesetze and Welten, the detail windows of each law and
//! of the flood of laws (`gz:`), the council and each proposal (`rat`,
//! `rat:<seat>`), the demand and the uprising of a world, „Das Reich“ with
//! its reports and sectors, and the empire overview (`tabellen`). The texts
//! are made here; the frontend only draws them
//! (`server/resources/js/windows/Politik.tsx`).

use laravel::time::SignedDuration;
use polis_core::politics::orders::{self, Proposal, Proposed};
use polis_core::politics::{
    Answer, Cause, Deed, Focus, Form, Law, Measure, Office, Order, Situation, Standing, mood, polity, realm, reasons,
    seat, weight_now,
};
use polis_core::republic;
use polis_core::universe::{Facility, Good, PER_MILLE, Rates};
use polis_core::{Command, GameMs, Param, Place, PlayerId, Settings, World};
use serde::Serialize;
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{Notice, Sheet, in_label, left_label};

/// The windows of politics.
pub const KEYS: &[&str] = &[
    "politik",
    "politik:gesetze",
    "politik:welten",
    "gz:",
    "rat",
    "rat:",
    "reich",
    "reich:meldungen",
    "reich:sektoren",
    "tabellen",
    "forderung:",
    "aufstand:",
];

/// Set a law: `data-a` = `<law>:<option>`.
const ENACT: &str = "gesetz";
/// Move the seat here: `data-a` = the world's handle.
const SEAT: &str = "sitz";
/// Give a world a form: `<handle>:<form>`.
const FORM: &str = "form";
/// A measure: `<handle>:<measure>`.
const MEASURE: &str = "massnahme";
/// An answer: `<handle>:<answer>`.
const ANSWER: &str = "antwort";
/// Follow a proposal: the seat.
const FOLLOW: &str = "folgen";
/// Put a proposal off: the seat.
const DEFER: &str = "spaeter";
/// No more proposals: the seat.
const SILENCE: &str = "nie";
/// Fill an empty seat.
const APPOINT: &str = "besetzen";
/// Focus of a sector: `<index>:<focus>`.
const FOCUS: &str = "fokus";
/// Free hand of a sector: the index.
const HAND: &str = "hand";
/// Cut a sector from the worlds without one.
const SECTOR: &str = "sektor";

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

fn open(label: impl Into<String>, window_key: impl Into<String>) -> Button {
    button(label, "open", window_key, true)
}

fn detail(label: impl Into<String>, window_key: impl Into<String>) -> Button {
    button(label, "dtopen", window_key, true)
}

fn line(text: impl Into<String>, note: Option<String>, buttons: Vec<Button>) -> Line {
    Line {
        text: text.into(),
        note,
        warn: false,
        buttons,
    }
}

fn warned(mut entry: Line, warn: bool) -> Line {
    entry.warn = warn;
    entry
}

fn section(heading: &str, lines: Vec<Line>) -> Section {
    Section {
        heading: heading.to_owned(),
        lines,
    }
}

/// How the form of rule at a new seat changes the fit of every world (§85).
fn fit_note(court: &Court<'_>, target: Place) -> String {
    let before = polis_core::politics::seat_form(&court.world, court.player);
    let after = polity(&court.world, target).form;
    let seat_before = court.seat();
    // The seat world has its bonus instead of a fit (§85).
    let fitted = |place: Place, seat_form: Form, seat_at: Option<Place>| {
        if Some(place) == seat_at {
            0
        } else {
            court.value(polity(&court.world, place).form.fitness(seat_form))
        }
    };
    let changes: Vec<String> = court
        .worlds()
        .into_iter()
        .filter_map(|place| {
            let change = fitted(place, after, Some(target)) - fitted(place, before, seat_before);
            (change != 0).then(|| format!("{} {}", court.name(place), signed(change)))
        })
        .collect();
    let told = if changes.is_empty() {
        "keine Welt spürt es".to_owned()
    } else {
        changes.join(" · ")
    };
    format!("Herrschaftsform am Sitz wird {}: {told}.", after.label())
}

fn signed(value: i64) -> String {
    match value {
        0 => "±0".to_owned(),
        more if more > 0 => format!("+{more}"),
        less => format!("−{}", less.unsigned_abs()),
    }
}

/// A tab of a window: another window to open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Tab {
    key: String,
    label: String,
    active: bool,
}

const POLITICS_TABS: &[(&str, &str)] = &[
    ("politik", "Lage"),
    ("politik:gesetze", "Gesetze"),
    ("politik:welten", "Welten"),
    ("politik:thron", "Thronfolge"),
    ("politik:haeuser", "Häuser"),
    ("rat", "Berater"),
    ("reich:sektoren", "Sektoren"),
];

const REALM_TABS: &[(&str, &str)] = &[
    ("reich", "Überblick"),
    ("reich:meldungen", "Meldungen"),
    ("reich:sektoren", "Sektoren"),
];

fn tabs(list: &[(&str, &str)], current: &str) -> Vec<Tab> {
    list.iter()
        .map(|(window_key, label)| Tab {
            key: (*window_key).to_owned(),
            label: (*label).to_owned(),
            active: *window_key == current,
        })
        .collect()
}

/// The politics of one player at the round's time.
struct Court<'view> {
    world: std::sync::Arc<World>,
    settings: &'view Settings,
    moment: GameMs,
    player: PlayerId,
}

impl Court<'_> {
    /// What a standing mechanic costs the viewer now (#167).
    fn price(&self, param: Param) -> i64 {
        polis_core::pricing::price(&self.world, self.settings, self.moment, self.player, param)
    }

    fn name(&self, place: Place) -> String {
        self.world
            .universe
            .planets
            .get(&place)
            .map_or_else(|| place.to_string(), |planet| planet.name.clone())
    }

    fn handle(&self, place: Place) -> String {
        self.world.universe.handle(place)
    }

    /// The names of at most `politics.bundle_names` worlds, then „und N
    /// weitere“: what a view of hundreds of worlds names per sector.
    fn bundled(&self, places: &[Place]) -> String {
        let shown = usize::try_from(self.value(Param::PoliticsBundleNames)).unwrap_or(1);
        let names = places
            .iter()
            .take(shown)
            .map(|place| self.name(*place))
            .collect::<Vec<_>>()
            .join(", ");
        match places.len().checked_sub(shown) {
            Some(rest) if rest > 0 => format!("{names} und {rest} weitere"),
            _ => names,
        }
    }

    fn place(&self, handle: &str) -> Option<Place> {
        self.world.universe.by_handle(self.player, handle)
    }

    fn worlds(&self) -> Vec<Place> {
        orders::worlds_of(&self.world, self.player)
    }

    fn mood(&self, place: Place) -> i64 {
        mood(&self.world, self.settings, self.moment, place)
    }

    fn value(&self, param: Param) -> i64 {
        self.settings.value(param, self.moment)
    }

    fn weeks(&self, millis: i64) -> i64 {
        millis / self.value(Param::PoliticsWeekMs).max(1)
    }

    fn left(&self, deadline: GameMs) -> String {
        left_label((deadline.0 - self.moment.0).max(0))
    }

    fn seat(&self) -> Option<Place> {
        seat(&self.world, self.player)
    }

    fn per_hour(&self, per_tick: i64) -> i64 {
        let tick = self.value(Param::ClockTickMs).max(1);
        let hour = i64::try_from(SignedDuration::from_hours(1).as_millis()).unwrap_or(i64::MAX);
        per_tick.saturating_mul(hour / tick)
    }

    fn reasons_text(&self, place: Place) -> String {
        reasons(&self.world, self.settings, self.moment, place)
            .iter()
            .map(|reason| format!("{} {}", reason.label, signed(reason.value)))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    fn council_picture(&self) -> String {
        let council = realm(&self.world, self.player).council;
        let count = i64::try_from(council.len()).unwrap_or(1).max(1);
        let mean = council
            .values()
            .map(|advisor| advisor.loyalty_at(self.settings, self.moment))
            .sum::<i64>()
            / count;
        let word = match orders_standing(mean, self) {
            Standing::Loyal => "gut",
            Standing::Grumbling => "kühl",
            Standing::Blocking => "schlecht",
            Standing::Leaving => "feindselig",
        };
        let (temper, laws, _) = orders::flood(&self.world, self.settings, self.moment, self.player);
        let murmur = if laws > temper.free {
            format!(" Er murrt über {laws} Gesetze in {} Wochen.", temper.window_weeks)
        } else {
            String::new()
        };
        format!("Haltung des Rates zu dir: {word} (Treue im Mittel {mean}).{murmur}")
    }
}

fn orders_standing(loyalty: i64, court: &Court<'_>) -> Standing {
    polis_core::politics::court::standing_of(loyalty, court.settings, court.moment)
}

fn court_of(viewer: Viewer<'_>) -> Court<'_> {
    Court {
        world: viewer.round.world_now(),
        settings: &viewer.round.settings,
        moment: viewer.round.game_time(),
        player: viewer.seat,
    }
}

fn window(title: &str, tab_list: &[Tab], sections: &[Section]) -> Value {
    json!({ "title": title, "tabs": tab_list, "sections": sections })
}

/// What a window of politics shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, argument: Option<&str>) -> Option<Value> {
    let court = court_of(viewer);
    court.world.players.get(&court.player)?;
    match window_key {
        "politik" => Some(window(
            "Hof und Politik",
            &tabs(POLITICS_TABS, window_key),
            &situation_page(&court),
        )),
        "politik:gesetze" => Some(window(
            "Hof und Politik: Gesetze",
            &tabs(POLITICS_TABS, window_key),
            &laws_page(&court),
        )),
        "politik:welten" => Some(window(
            "Hof und Politik: Welten",
            &tabs(POLITICS_TABS, window_key),
            &worlds_page(&court),
        )),
        "rat" => Some(window(
            "Der Rat",
            &tabs(POLITICS_TABS, window_key),
            &council_page(&court),
        )),
        "reich" => Some(window("Das Reich", &tabs(REALM_TABS, window_key), &realm_page(&court))),
        "reich:meldungen" => Some(window(
            "Das Reich: Meldungen",
            &tabs(REALM_TABS, window_key),
            &reports_page(&court),
        )),
        "reich:sektoren" => Some(window(
            "Das Reich: Sektoren",
            &tabs(REALM_TABS, window_key),
            &sectors_page(&court),
        )),
        "tabellen" => table(&court, argument),
        _ => keyed(&court, window_key),
    }
}

fn keyed(court: &Court<'_>, window_key: &str) -> Option<Value> {
    let (kind, rest) = window_key.split_once(':')?;
    match kind {
        "gz" if rest == "flut" => Some(window("Gesetzesflut", &[], &flood_page(court))),
        "gz" => {
            let statute = Law::from_code(rest)?;
            Some(window(
                &format!("Gesetz: {}", short_label(statute)),
                &[],
                &law_page(court, statute),
            ))
        }
        "rat" => {
            let office = Office::from_code(rest)?;
            Some(window(
                &format!("Vorschlag: {}", office.label()),
                &[],
                &proposal_page(court, office),
            ))
        }
        "forderung" => {
            let place = court.place(rest)?;
            Some(window(
                &format!("Forderung von {}", court.name(place)),
                &[],
                &demand_page(court, place),
            ))
        }
        "aufstand" => {
            let place = court.place(rest)?;
            Some(window(
                &format!("Aufstand auf {}", court.name(place)),
                &[],
                &uprising_page(court, place),
            ))
        }
        _ => None,
    }
}

fn short_label(statute: Law) -> &'static str {
    if statute.administrative() {
        "Verwaltung"
    } else {
        statute.label()
    }
}

fn situation_page(court: &Court<'_>) -> Vec<Section> {
    let (temper, laws, next) = orders::flood(&court.world, court.settings, court.moment, court.player);
    let mut lines = vec![line(court.council_picture(), None, vec![open("Der Rat", "rat")])];
    if let Some(place) = court.seat() {
        lines.push(line(
            format!(
                "Herrschersitz: {}, {}",
                court.name(place),
                polity(&court.world, place).form.label()
            ),
            Some(format!("Stimmung {}", court.mood(place))),
            vec![open("Welten", "politik:welten")],
        ));
    }
    lines.push(line(
        format!("Gesetze in {} Wochen: {laws}", temper.window_weeks),
        Some(flood_next(next)),
        vec![detail("Gesetzesflut", "gz:flut")],
    ));
    let mut open_lines = Vec::new();
    for place in court.worlds() {
        match polity(&court.world, place).situation {
            Some(Situation::Demand { deadline, .. }) => open_lines.push(warned(
                line(
                    format!("Forderung von {}", court.name(place)),
                    Some(format!("Stimmung {} · {}", court.mood(place), court.left(deadline))),
                    vec![open("Öffnen", format!("forderung:{}", court.handle(place)))],
                ),
                true,
            )),
            Some(Situation::Uprising { deadline, .. }) => open_lines.push(warned(
                line(
                    format!("Aufstand auf {}", court.name(place)),
                    Some(court.left(deadline)),
                    vec![open("Öffnen", format!("aufstand:{}", court.handle(place)))],
                ),
                true,
            )),
            None => {}
        }
    }
    if open_lines.is_empty() {
        open_lines.push(line("Keine Welt fordert gerade etwas.", None, Vec::new()));
    }
    let stored = realm(&court.world, court.player);
    let laws = Law::ALL
        .iter()
        .filter(|statute| !statute.administrative())
        .map(|statute| {
            let option = stored.option_of(*statute);
            line(
                format!("{}: {}", statute.label(), statute.options()[option]),
                Some(format!("Bringt: {}", statute.gains()[option])),
                vec![detail("Folgen im Detail", format!("gz:{}", statute.code()))],
            )
        })
        .collect();
    vec![
        section("LAGE", lines),
        section("WAS DICH BRAUCHT", open_lines),
        section("GESETZE", laws),
    ]
}

fn flood_next(next: i64) -> String {
    if next > 0 {
        format!("Das nächste Gesetz kostet −{next} Haltung bei Rat und Hof.")
    } else {
        "Das nächste Gesetz bleibt ohne Unmut.".to_owned()
    }
}

fn laws_page(court: &Court<'_>) -> Vec<Section> {
    let stored = realm(&court.world, court.player);
    let (temper, laws, next) = orders::flood(&court.world, court.settings, court.moment, court.player);
    let head = line(
        format!("Gesetze in {} Wochen: {laws}", temper.window_weeks),
        Some(format!(
            "{} Jedes Gesetz gilt sofort im ganzen Reich; Rat, Hof und Welten halten sich daran, aber je mehr in kurzer Zeit kommen, desto weniger mögen sie es.",
            flood_next(next)
        )),
        vec![detail("Gesetzesflut", "gz:flut")],
    );
    let realm_laws = Law::ALL
        .iter()
        .filter(|statute| !statute.administrative())
        .map(|statute| {
            let option = stored.option_of(*statute);
            line(
                format!("{}: {}", statute.label(), statute.options()[option]),
                Some(format!("Bringt: {}", statute.gains()[option])),
                vec![detail("Folgen im Detail", format!("gz:{}", statute.code()))],
            )
        })
        .collect();
    let admin = Law::ALL
        .iter()
        .filter(|statute| statute.administrative())
        .map(|statute| {
            let holds = stored.option_of(*statute) == 1;
            let blocked = orders::blocked(
                &court.world,
                court.settings,
                court.moment,
                court.player,
                *statute,
                usize::from(stored.option_of(*statute) == 0),
            );
            let state = if holds { "GILT" } else { "AUS" };
            let note = match &blocked {
                Some(reason) => format!("{} Stand: {state}. {reason}.", statute.gains()[0]),
                None => format!("{} Stand: {state}.", statute.gains()[0]),
            };
            let code = statute.code();
            line(
                statute.label(),
                Some(note),
                vec![
                    button("Gilt", ENACT, format!("{code}:1"), blocked.is_none()),
                    button("Aus", ENACT, format!("{code}:0"), blocked.is_none()),
                ],
            )
        })
        .collect();
    vec![
        section("GESETZESFLUT", vec![head]),
        section("GESETZE DES REICHES", realm_laws),
        section("VERWALTUNG", admin),
    ]
}

/// Who disapproves of the next law and what follows (§87).
fn who_minds(court: &Court<'_>, cost: i64) -> Vec<Line> {
    let stored = realm(&court.world, court.player);
    let mut lines = Vec::new();
    for (office, advisor) in &stored.council {
        let today = advisor.loyalty_at(court.settings, court.moment);
        let mut after_advisor = advisor.clone();
        after_advisor.shift(court.settings, court.moment, -cost, true);
        let after = after_advisor.loyalty_at(court.settings, court.moment);
        lines.push(line(
            format!("Rat: {} {}", office.label(), advisor.name),
            Some(format!(
                "Treue heute {today}, danach {after}: {}",
                consequence(court, today, after)
            )),
            Vec::new(),
        ));
    }
    for place in court.worlds() {
        let entry = polity(&court.world, place);
        let minds = orders::world_minds(&court.world, court.settings, court.moment, court.player, place, cost);
        if minds > 0 {
            let today = court.mood(place);
            let factor = polis_core::politics::trait_factor(court.settings, court.moment, &entry.traits);
            let after = today - minds * factor / polis_core::universe::PER_MILLE;
            lines.push(line(
                format!("{}: {}", court.name(place), entry.form.label()),
                Some(format!(
                    "Stimmung heute {today}, danach {after}: {}",
                    if after < court.value(Param::PoliticsDemandMood) {
                        "fordert dann Mitsprache"
                    } else if after < today {
                        "hält sich daran, mag es nicht"
                    } else {
                        "nimmt es hin"
                    }
                )),
                Vec::new(),
            ));
        }
    }
    lines
}

fn consequence(court: &Court<'_>, today: i64, after: i64) -> &'static str {
    match orders_standing(after, court) {
        Standing::Leaving => "wird dich verlassen",
        Standing::Blocking => "blockiert dann Gesetze seines Bereichs",
        Standing::Grumbling if after < today => "hält sich daran, mag es nicht; sein Bereich leistet weniger",
        _ if after < today => "hält sich daran, mag es nicht",
        _ => "nimmt es hin",
    }
}

fn law_page(court: &Court<'_>, statute: Law) -> Vec<Section> {
    let stored = realm(&court.world, court.player);
    let current = stored.option_of(statute);
    let (temper, laws, next) = orders::flood(&court.world, court.settings, court.moment, court.player);
    let head = line(
        format!(
            "gilt: {} · Gesetze in {} Wochen: {laws}",
            statute.options()[current],
            temper.window_weeks
        ),
        Some(format!("Ein Gesetz gilt sofort im ganzen Reich. {}", flood_next(next))),
        vec![detail("Gesetzesflut", "gz:flut")],
    );
    let mut options = Vec::new();
    for (index, option) in statute.options().iter().enumerate() {
        if index == current {
            continue;
        }
        let blocked = orders::blocked(&court.world, court.settings, court.moment, court.player, statute, index);
        let effect = orders::law_effect(&court.world, court.settings, court.moment, court.player, statute, index);
        let moods = court
            .worlds()
            .iter()
            .filter_map(|place| {
                let factor = polis_core::politics::trait_factor(
                    court.settings,
                    court.moment,
                    &polity(&court.world, *place).traits,
                );
                let change = effect * factor / polis_core::universe::PER_MILLE;
                (change != 0).then(|| format!("{} {}", court.name(*place), signed(change)))
            })
            .collect::<Vec<_>>();
        let moods = if moods.is_empty() {
            "niemand regt sich".to_owned()
        } else {
            moods.join(" · ")
        };
        let gain = statute
            .gains()
            .get(index)
            .copied()
            .unwrap_or_else(|| statute.gains()[0]);
        let mut note = format!("Bringt: {gain}. Wechsel zu „{option}“ ändert die Stimmung: {moods}.");
        if let Some(reason) = &blocked {
            note = format!("{note} Gesperrt: {reason}.");
        }
        options.push(line(
            format!("{}: {option}", short_label(statute)),
            Some(note),
            vec![button(
                format!("Erlassen: {option}"),
                ENACT,
                format!("{}:{index}", statute.code()),
                blocked.is_none(),
            )],
        ));
    }
    vec![
        section("DAS GESETZ", vec![head]),
        section("DEINE MÖGLICHKEITEN", options),
        section("RAT, HOF UND WELTEN DANACH", who_minds(court, next)),
    ]
}

fn flood_page(court: &Court<'_>) -> Vec<Section> {
    let stored = realm(&court.world, court.player);
    let (temper, laws, next) = orders::flood(&court.world, court.settings, court.moment, court.player);
    let head = line(
        format!(
            "Gesetze in {} Wochen: {laws} · ohne Unmut: {} · nächstes: {}",
            temper.window_weeks,
            temper.free,
            if next > 0 {
                format!("−{next} Haltung")
            } else {
                "ohne Unmut".to_owned()
            }
        ),
        Some(court.council_picture()),
        Vec::new(),
    );
    let curve = (1..=i64::try_from(Law::ALL.len()).unwrap_or_default())
        .map(|ordinal| {
            line(
                format!("{ordinal}. Gesetz"),
                Some(format!(
                    "{} Haltung je Berater und Treue je Ratssitz",
                    signed(-temper.cost(ordinal))
                )),
                Vec::new(),
            )
        })
        .collect();
    let counting: Vec<Line> = stored
        .enacted
        .iter()
        .filter(|done| court.moment.0 - done.moment.0 < temper.window_ms)
        .map(|done| {
            line(
                format!("{}: {}", short_label(done.statute), done.statute.options()[done.option]),
                Some(format!(
                    "kostete {} · zählt noch {} Wochen",
                    signed(-done.cost),
                    court.weeks(temper.window_ms - (court.moment.0 - done.moment.0))
                )),
                Vec::new(),
            )
        })
        .collect();
    let fits = court
        .worlds()
        .iter()
        .map(|place| {
            line(
                format!("{}: {}", court.name(*place), polity(&court.world, *place).form.label()),
                Some(format!(
                    "Stimmung {} · {}",
                    court.mood(*place),
                    court.reasons_text(*place)
                )),
                Vec::new(),
            )
        })
        .collect();
    vec![
        section("GESETZESFLUT", vec![head]),
        section("WIE DER UNMUT WÄCHST", curve),
        section(
            "GESETZE, DIE NOCH ZÄHLEN",
            if counting.is_empty() {
                vec![line(
                    format!(
                        "In den letzten {} Wochen hast du kein Gesetz erlassen.",
                        temper.window_weeks
                    ),
                    None,
                    Vec::new(),
                )]
            } else {
                counting
            },
        ),
        section("RAT UND BERATER BEIM NÄCHSTEN GESETZ", who_minds(court, next)),
        section("WIE JEDE WELT ZUR FORM DES SITZES PASST", fits),
    ]
}

fn worlds_page(court: &Court<'_>) -> Vec<Section> {
    let Some(seat_place) = court.seat() else {
        return Vec::new();
    };
    let seat_name = court.name(seat_place);
    let price = orders::seat_price(&court.world, court.settings, court.moment, court.player);
    let bonus = court.value(Param::PoliticsSeatBonus);
    let lock = court.value(Param::PoliticsSeatLockWeeks);
    let locked = orders::seat_locked_until(&court.world, court.settings, court.moment, court.player);
    let affords = court
        .world
        .universe
        .planets
        .get(&seat_place)
        .is_some_and(|planet| planet.affords(price));
    let occupied = polity(&court.world, seat_place).occupier.is_some();
    let mut sections = Vec::new();
    for place in court.worlds() {
        let entry = polity(&court.world, place);
        let name = court.name(place);
        let handle = court.handle(place);
        let mut lines = vec![line(
            format!("Stimmung {}", court.mood(place)),
            Some(court.reasons_text(place)),
            Vec::new(),
        )];
        lines.push(line(
            format!("Herrschaftsform: {}", entry.form.label()),
            Some(form_note(court, entry.form)),
            Form::ALL
                .iter()
                .filter(|form| **form != entry.form)
                .map(|form| button(form.label(), FORM, format!("{handle}:{}", form.code()), true))
                .collect(),
        ));
        if entry.form == Form::Republic {
            lines.push(elected_line(court, place));
        }
        if place == seat_place {
            lines.push(line(
                if occupied {
                    format!("Herrschersitz unter Besatzung: −{bonus} Stimmung")
                } else {
                    format!("Herrschersitz: +{bonus} Stimmung")
                },
                Some(format!(
                    "Hier sitzt der Herrscher. Besatzung: {}. Unter Besatzung wird der Bonus zu −{bonus}, und der Sitz zieht nur mit Zustimmung des Besatzers um.",
                    if occupied { "ja, besetzt" } else { "keine" }
                )),
                Vec::new(),
            ));
        } else {
            let pay_note = if affords {
                format!("{seat_name} hat genug, das reicht.")
            } else {
                format!("{seat_name} hat zu wenig.")
            };
            let reason = if occupied {
                Some(format!(
                    "{seat_name} ist besetzt: ohne Zustimmung des Besatzers zieht der Sitz nicht um."
                ))
            } else {
                locked.map(|until| format!("Noch gesperrt: {}.", court.left(until)))
            };
            let mut note = format!(
                "Kostet {} Adamant und {} Psikristall aus {seat_name}. {pay_note} Folge: {name} +{bonus} Stimmung, {seat_name} −{bonus}. Danach {lock} Wochen gesperrt. Besatzung: keine.",
                grouped(price.adamant),
                grouped(price.psikristall)
            );
            note.push(' ');
            note.push_str(&fit_note(court, place));
            if let Some(why) = &reason {
                note.push(' ');
                note.push_str(why);
            }
            lines.push(line(
                "Herrschersitz hierher verlegen",
                Some(note),
                vec![button(
                    "Herrschersitz hierher verlegen",
                    SEAT,
                    handle.clone(),
                    affords && reason.is_none(),
                )],
            ));
        }
        lines.push(measures_line(court, &handle, &name, seat_place));
        lines.extend(feast_line(court, place));
        sections.push(section(&name.to_uppercase(), lines));
    }
    sections
}

/// Who governs a republic world: the house with the most votes (§91).
fn elected_line(court: &Court<'_>, place: Place) -> Line {
    let (electors, votes) = republic::governor(&court.world, court.player).map_or_else(
        || ("den Bürgern".to_owned(), court.mood(place)),
        |vote| (vote.house.name().to_owned(), vote.votes),
    );
    line(
        format!("Statthalter gewählt von {electors} ({votes} Stimmen)"),
        Some(
            "Jedes Haus, das dein Reich kennt, stimmt mit seinem Ansehen ab; das Haus mit den meisten Stimmen bestimmt den Statthalter. Solange kein Haus abstimmt, wählen die Bürger mit ihrer Stimmung."
                .to_owned(),
        ),
        Vec::new(),
    )
}

/// The last feast of a world while it still counts (§91).
fn feast_line(court: &Court<'_>, place: Place) -> Option<Line> {
    let entry = polity(&court.world, place);
    let memory = entry
        .memories
        .iter()
        .rev()
        .find(|memory| memory.cause == Cause::Feast)?;
    let current = weight_now(court.settings, court.moment, &entry.traits, memory);
    if current <= 0 {
        return None;
    }
    let fade = court
        .value(Param::PoliticsMemoryFadeWeeks)
        .saturating_mul(court.value(Param::PoliticsWeekMs));
    let ends = memory.since.0.saturating_add(fade) - court.moment.0;
    Some(line(
        format!("Fest: Stimmung {}, klingt ab {}", signed(current), in_label(ends)),
        Some(format!(
            "Ein Fest wirkt einmal und verblasst dann gleichmäßig über {} Wochen.",
            court.value(Param::PoliticsMemoryFadeWeeks)
        )),
        Vec::new(),
    ))
}

fn measures_line(court: &Court<'_>, handle: &str, name: &str, seat_place: Place) -> Line {
    let measures = Measure::ALL
        .iter()
        .map(|measure| {
            let cost = measure.price(&court.world, court.settings, court.moment, court.player);
            let affordable = court
                .world
                .universe
                .planets
                .get(&seat_place)
                .is_some_and(|planet| planet.affords(cost));
            let label = if *measure == Measure::Feast {
                format!("Fest auf {name} ausrichten")
            } else {
                measure.label().to_owned()
            };
            button(
                label,
                MEASURE,
                format!("{handle}:{}", measure_code(*measure)),
                affordable,
            )
        })
        .collect();
    line(
        "Maßnahmen",
        Some(format!(
            "Fest: {} Stimmung für {} Psikristall, auf einer Republik {}. Steuergeschenk: {} Stimmung für {} Adamant, neidische Welten {}. Garnison: +{} Stärke für {} Adamant, {} Stimmung.",
            signed(court.value(Param::PoliticsFeastMood)),
            grouped(court.value(Param::PoliticsFeastCost)),
            signed(court.value(Param::PoliticsFeastMood) * court.value(Param::PoliticsRepublicFeastShare) / PER_MILLE),
            signed(court.value(Param::PoliticsTaxgiftMood)),
            grouped(court.price(Param::PoliticsTaxgiftCost)),
            signed(court.value(Param::PoliticsTaxgiftEnvy)),
            grouped(court.value(Param::PoliticsGarrisonStrength)),
            grouped(court.price(Param::PoliticsGarrisonCost)),
            signed(court.value(Param::PoliticsGarrisonMood)),
        )),
        measures,
    )
}

fn measure_code(measure: Measure) -> &'static str {
    measure.code()
}

fn form_note(court: &Court<'_>, form: Form) -> String {
    format!(
        "{}. Ein Wechsel kostet {} Stimmung.",
        match form {
            Form::People => "Forschung und Stimmung; Krieg braucht Zustimmung",
            Form::Estates => "Handel, treue Berater; die Häuser wollen gefragt werden",
            Form::Governor => "schneller bauen; Tribut weckt Unruhe",
            Form::Tyranny => "keine Unruhe aus Angst, Rüstung; freie Welten wenden sich ab",
            Form::Republic => "die Häuser wählen den Statthalter; ein Fest wirkt stärker",
        },
        signed(court.value(Param::PoliticsFormChangeMood))
    )
}

fn council_page(court: &Court<'_>) -> Vec<Section> {
    let stored = realm(&court.world, court.player);
    let mut lines = vec![line(court.council_picture(), None, Vec::new())];
    for office in Office::ALL {
        let Some(advisor) = stored.council.get(office) else {
            lines.push(warned(
                line(
                    format!("{}: Sitz leer", office.label()),
                    Some(format!(
                        "{}: −{} ‰ Ertrag, bis jemand den Sitz übernimmt (Treue {}).",
                        office.domain(),
                        polis_core::universe::PER_MILLE
                            - polis_core::politics::office_share(
                                &court.world,
                                court.settings,
                                court.moment,
                                court.player,
                                *office
                            ),
                        court.value(Param::PoliticsLoyaltyRestaff)
                    )),
                    vec![button("Besetzen", APPOINT, office.code(), true)],
                ),
                true,
            ));
            continue;
        };
        let loyalty = advisor.loyalty_at(court.settings, court.moment);
        let traits = advisor
            .traits
            .iter()
            .map(|item| item.label())
            .collect::<Vec<_>>()
            .join(", ");
        let proposal = orders::proposal(&court.world, court.settings, court.moment, court.player, *office);
        let mut note = format!("{} · Treue {loyalty} · {traits}", office.domain());
        let buttons = if let Some(found) = proposal {
            note = format!("{note} · schlägt vor: {}", proposal_title(court, found));
            vec![open("Öffnen", format!("rat:{}", office.code()))]
        } else {
            note.push_str(" · schlägt gerade nichts vor");
            Vec::new()
        };
        lines.push(warned(
            line(format!("{} {}", office.label(), advisor.name), Some(note), buttons),
            orders_standing(loyalty, court) != Standing::Loyal,
        ));
    }
    vec![section("DIE SITZE DES RATES", lines)]
}

fn proposal_title(court: &Court<'_>, proposal: Proposal) -> String {
    let name = court.name(proposal.world);
    match proposal.kind {
        Proposed::Cathedral => format!("Sonnenkathedrale auf {name} ausbauen"),
        Proposed::Vault => format!("Gewölbe auf {name} ausbauen"),
        Proposed::Feast => format!("Ein Fest auf {name} geben"),
        Proposed::Garrison => format!("Garnison auf {name} verstärken"),
        Proposed::Estates => format!("Auf {name} einen Ständerat einsetzen"),
    }
}

fn proposal_page(court: &Court<'_>, office: Office) -> Vec<Section> {
    let stored = realm(&court.world, court.player);
    let Some(advisor) = stored.council.get(&office) else {
        return vec![section(
            "VORSCHLAG",
            vec![line(format!("Der Sitz {} ist leer.", office.label()), None, Vec::new())],
        )];
    };
    let Some(proposal) = orders::proposal(&court.world, court.settings, court.moment, court.player, office) else {
        return vec![section(
            "VORSCHLAG",
            vec![line(
                format!("{} {} schlägt gerade nichts vor.", office.label(), advisor.name),
                None,
                Vec::new(),
            )],
        )];
    };
    let (occasion, decide, effect, cost, verb) = proposal_texts(court, proposal);
    let loyalty = format!(
        "Treue: befolgt +{}, nach {} Mal „Später“ −{}. Heute {}.",
        court.value(Param::PoliticsLoyaltyFollowed),
        court.value(Param::PoliticsIgnoredLimit),
        court.value(Param::PoliticsLoyaltyIgnored),
        advisor.loyalty_at(court.settings, court.moment)
    );
    let code = office.code();
    vec![
        section(
            "VORSCHLAG",
            vec![
                line(
                    format!(
                        "{} {} schlägt vor: {}",
                        office.label(),
                        advisor.name,
                        proposal_title(court, proposal)
                    ),
                    Some(occasion),
                    Vec::new(),
                ),
                line(decide, Some(effect), Vec::new()),
                line(cost, Some(loyalty), Vec::new()),
            ],
        ),
        section(
            "DEINE WAHL",
            vec![line(
                "Tun, später entscheiden oder diesen Sitz nichts mehr vorschlagen lassen.",
                None,
                vec![
                    button(verb, FOLLOW, code, true),
                    button("Später", DEFER, code, true),
                    button("Nie wieder", SILENCE, code, true),
                ],
            )],
        ),
    ]
}

/// The occasion, the decision, the effect, the cost and the verb of a proposal (§47).
fn proposal_texts(court: &Court<'_>, proposal: Proposal) -> (String, String, String, String, &'static str) {
    let name = court.name(proposal.world);
    let rates = Rates::valid_at(court.settings, court.moment);
    let planet = court.world.universe.planets.get(&proposal.world);
    match proposal.kind {
        Proposed::Cathedral | Proposed::Vault => {
            let facility = if proposal.kind == Proposed::Cathedral {
                Facility::SunCathedral
            } else {
                Facility::Vault
            };
            let price = planet.map(|found_planet| found_planet.cost(facility, court.settings, court.moment));
            let energy = planet.map(|found_planet| found_planet.energy(&rates));
            let occasion = if proposal.kind == Proposed::Cathedral {
                energy.map_or_else(String::new, |power| {
                    format!(
                        "Anlass: {name} fehlt Energie: {} von {}.",
                        grouped(power.made),
                        grouped(power.needed)
                    )
                })
            } else {
                format!("Anlass: ein Lager auf {name} läuft voll.")
            };
            let effect = if proposal.kind == Proposed::Cathedral {
                format!(
                    "Wirkung: +{} Energie, die Förderer laufen wieder voller.",
                    grouped(court.value(Param::WorldsCathedralEnergy))
                )
            } else {
                format!(
                    "Wirkung: +{} Platz je Rohstoff, nichts geht mehr verloren.",
                    grouped(court.value(Param::WorldsVaultStore))
                )
            };
            let cost = price.map_or_else(String::new, |price| {
                let enough = planet.is_some_and(|found_planet| found_planet.affords(price));
                format!(
                    "Kostet {} Adamant und {} Psikristall aus {name}{}",
                    grouped(price.adamant),
                    grouped(price.psikristall),
                    if enough {
                        "; das reicht."
                    } else {
                        "; dafür fehlen dir Rohstoffe."
                    }
                )
            });
            (
                occasion,
                format!(
                    "Du entscheidest: ob der {} auf {name} ausgebaut wird.",
                    facility.label()
                ),
                effect,
                cost,
                "Ausbauen",
            )
        }
        Proposed::Feast => (
            format!("Anlass: die Stimmung auf {name} ist {}.", court.mood(proposal.world)),
            format!("Du entscheidest: ob {name} ein Fest zu deinen Ehren bekommt."),
            format!(
                "Wirkung: {} Stimmung, die schneller verfliegt als ein Recht.",
                signed(court.value(Param::PoliticsFeastMood))
            ),
            format!("Kostet {} Psikristall.", grouped(court.value(Param::PoliticsFeastCost))),
            "Fest geben",
        ),
        Proposed::Garrison => (
            format!("Anlass: auf {name} erheben sich Aufständische."),
            format!("Du entscheidest: ob die Garnison auf {name} verstärkt wird."),
            format!(
                "Wirkung: +{} Stärke der Garnison, {} Stimmung.",
                grouped(court.value(Param::PoliticsGarrisonStrength)),
                signed(court.value(Param::PoliticsGarrisonMood))
            ),
            format!("Kostet {} Adamant.", grouped(court.price(Param::PoliticsGarrisonCost))),
            "Garnison verstärken",
        ),
        Proposed::Estates => (
            format!("Anlass: {name} fordert Mitsprache."),
            format!("Du entscheidest: ob {name} einen Ständerat bekommt."),
            format!(
                "Wirkung: {} Stimmung, die Forderung ist erfüllt.",
                signed(court.value(Param::PoliticsGrantedMood))
            ),
            "Kostet nichts, aber die Häuser wollen künftig gefragt werden.".to_owned(),
            "Ständerat einsetzen",
        ),
    }
}

fn demand_page(court: &Court<'_>, place: Place) -> Vec<Section> {
    let name = court.name(place);
    let handle = court.handle(place);
    let Some(Situation::Demand { deadline, .. }) = polity(&court.world, place).situation else {
        return vec![section(
            "FORDERUNG",
            vec![line(format!("{name} fordert gerade nichts."), None, Vec::new())],
        )];
    };
    let line_up = court.value(Param::PoliticsUprisingMood);
    let granted = signed(court.value(Param::PoliticsGrantedMood));
    let head = vec![
        line(
            format!("{name} fordert Mitsprache"),
            Some(format!(
                "Stimmung {} · {}",
                court.mood(place),
                court.reasons_text(place)
            )),
            Vec::new(),
        ),
        line(
            format!("Frist: {}", court.left(deadline)),
            Some(format!(
                "Ohne Antwort entscheidet die Welt selbst: bleibt die Stimmung unter {line_up}, wird daraus ein Aufstand."
            )),
            Vec::new(),
        ),
    ];
    let choice = |label: &str, answer: Answer, happens: String| {
        line(
            label.to_owned(),
            Some(format!("Das geschieht: {happens}")),
            vec![button(label, ANSWER, format!("{handle}:{}", answer.code()), true)],
        )
    };
    let choices = vec![
        choice(
            "Volksherrschaft zulassen",
            Answer::AllowPeople,
            format!(
                "{name} wählt seine Führung selbst, Stimmung {granted}. Welten unter deinem Sitz messen das an ihrer eigenen Form."
            ),
        ),
        choice(
            "Ständerat einsetzen",
            Answer::Estates,
            format!(
                "Die Häuser von {name} sitzen im Ständerat, Stimmung {granted}. Sie wollen künftig bei Gesetzen gefragt werden."
            ),
        ),
        choice(
            "Niederschlagen",
            Answer::PutDown,
            format!(
                "{name} {} Stimmung, freiheitsliebende Welten {}. Du giltst als Tyrann.",
                signed(court.value(Param::PoliticsPutdownMood)),
                signed(court.value(Param::PoliticsPutdownHeard))
            ),
        ),
    ];
    vec![section("FORDERUNG", head), section("DEINE MÖGLICHKEITEN", choices)]
}

fn uprising_page(court: &Court<'_>, place: Place) -> Vec<Section> {
    let name = court.name(place);
    let handle = court.handle(place);
    let entry = polity(&court.world, place);
    let Some(Situation::Uprising { deadline, strength, .. }) = entry.situation else {
        return vec![section(
            "AUFSTAND",
            vec![line(format!("Auf {name} ist es ruhig."), None, Vec::new())],
        )];
    };
    let loot = court.value(Param::PoliticsUprisingLoot);
    let next = court
        .worlds()
        .into_iter()
        .filter(|other| *other != place)
        .map(|other| court.name(other))
        .next()
        .unwrap_or_default();
    let strong = entry.garrison >= strength;
    let head = vec![
        line(
            format!(
                "Stärke der Aufständischen: {} · deine Garnison: {}",
                grouped(strength),
                grouped(entry.garrison)
            ),
            Some(format!(
                "Stimmung {} · {}",
                court.mood(place),
                court.reasons_text(place)
            )),
            Vec::new(),
        ),
        warned(
            line(
                format!("Frist: {}", court.left(deadline)),
                Some(format!(
                    "Dann plündern sie −{loot} ‰ des Lagers, und der Aufstand weitet sich aus{}.",
                    if next.is_empty() {
                        String::new()
                    } else {
                        format!(" bis nach {next}")
                    }
                )),
                Vec::new(),
            ),
            true,
        ),
    ];
    let guild_fee = court.value(Param::PoliticsGuildFee);
    let seat_affords = court
        .seat()
        .and_then(|seat_place| court.world.universe.planets.get(&seat_place))
        .is_some_and(|planet| planet.stock_of(Good::Psikristall) >= guild_fee);
    let helpers = vec![
        line(
            "Die Gilde schlägt den Aufstand für dich nieder",
            Some(format!(
                "Das geschieht: Die Gilde nimmt {} Psikristall und hält Ordnung; {name} {} Stimmung, keiner nennt dich Tyrann.",
                grouped(guild_fee),
                signed(court.value(Param::PoliticsGuildMood))
            )),
            vec![button(
                "Der Gilde antragen",
                ANSWER,
                format!("{handle}:{}", Answer::AskGuild.code()),
                seat_affords,
            )],
        ),
        line(
            "Mit der eigenen Garnison",
            Some(if strong {
                format!(
                    "Das geschieht: Deine Garnison ist stark genug; {name} {} Stimmung, freiheitsliebende Welten hören davon.",
                    signed(court.value(Param::PoliticsPutdownMood))
                )
            } else {
                format!(
                    "Das geschieht: Deine Garnison ist zu schwach; der Aufstand wächst um {}, {name} {} Stimmung.",
                    grouped(court.value(Param::PoliticsUprisingGrowth)),
                    signed(court.value(Param::PoliticsSpreadMood))
                )
            }),
            vec![
                button(
                    "Allein versuchen",
                    ANSWER,
                    format!("{handle}:{}", Answer::Alone.code()),
                    true,
                ),
                button(
                    "Garnison verstärken",
                    MEASURE,
                    format!("{handle}:{}", Measure::Garrison.code()),
                    true,
                ),
            ],
        ),
    ];
    vec![section("AUFSTAND", head), section("WER HELFEN KANN", helpers)]
}

fn realm_page(court: &Court<'_>) -> Vec<Section> {
    let stored = realm(&court.world, court.player);
    let worlds = court.worlds();
    let in_sectors = worlds
        .iter()
        .filter(|place| stored.sector_of(**place).is_some())
        .count();
    let reports = reports_of(court).len();
    vec![section(
        "DEIN REICH",
        vec![
            line(
                format!("{} Welten, {} Sektoren", worlds.len(), stored.sectors.len()),
                Some(format!(
                    "{in_sectors} Welten führen Statthalter. Zu dir kommen nur die Ausnahmen: Meldungen, die sie nicht allein entscheiden dürfen."
                )),
                vec![open("Sektoren", "reich:sektoren")],
            ),
            line(
                format!("{reports} Meldungen brauchen dich"),
                None,
                vec![open("Meldungen", "reich:meldungen")],
            ),
            line(
                "Alle Welten vergleichen",
                None,
                vec![open("Reichsübersicht", "tabellen")],
            ),
        ],
    )]
}

/// A report of a sector for the ruler.
struct Report {
    place: Place,
    sector: String,
    kind: ReportKind,
}

enum ReportKind {
    Unrest(GameMs),
    Shortage(Good),
}

fn short_good(court: &Court<'_>, place: Place) -> Option<Good> {
    let planet = court.world.universe.planets.get(&place)?;
    let rates = Rates::valid_at(court.settings, court.moment);
    let tick = planet.clone().step(&rates);
    let ticks = court.value(Param::WorldsShortTicks);
    planet
        .wants
        .iter()
        .find(|(good, wanted)| {
            let made = tick.made.get(*good).copied().unwrap_or(0);
            made < **wanted && planet.stock_of(**good) < wanted.saturating_mul(ticks)
        })
        .map(|(good, _)| *good)
}

fn reports_of(court: &Court<'_>) -> Vec<Report> {
    let stored = realm(&court.world, court.player);
    let mut reports = Vec::new();
    for sector in stored.sectors.iter().filter(|sector| !sector.free_hand) {
        for place in &sector.worlds {
            if let Some(Situation::Demand { deadline, .. }) = polity(&court.world, *place).situation {
                reports.push(Report {
                    place: *place,
                    sector: sector.name.clone(),
                    kind: ReportKind::Unrest(deadline),
                });
            }
            if let Some(good) = short_good(court, *place) {
                reports.push(Report {
                    place: *place,
                    sector: sector.name.clone(),
                    kind: ReportKind::Shortage(good),
                });
            }
        }
    }
    reports
}

fn reports_page(court: &Court<'_>) -> Vec<Section> {
    let reports = reports_of(court);
    let free = realm(&court.world, court.player)
        .sectors
        .iter()
        .filter(|sector| sector.free_hand)
        .count();
    let mut lines = vec![line(
        format!("Nur Ausnahmen kommen zu dir. {free} Sektoren führen Statthalter mit freier Hand."),
        None,
        Vec::new(),
    )];
    if reports.is_empty() {
        lines.push(line("Nichts braucht dich gerade.", None, Vec::new()));
    }
    for report in reports {
        let name = court.name(report.place);
        let handle = court.handle(report.place);
        let answer = |label: &str, answer: Answer, enabled: bool| {
            button(label, ANSWER, format!("{handle}:{}", answer.code()), enabled)
        };
        lines.push(warned(
            match report.kind {
                ReportKind::Unrest(deadline) => line(
                    format!("Unruhen auf {name}"),
                    Some(format!(
                        "Sektor {} · Stimmung {} · {}. Die Stimmung kippt; ohne Eingriff wird daraus ein Aufstand. Truppen aus dem Nachbarn: schnell, +{} Garnison. Abgaben senken: {} Stimmung, weniger Ertrag. Statthalter machen lassen: er entscheidet nach seinem Wesen, {} Stimmung.",
                        report.sector,
                        court.mood(report.place),
                        court.left(deadline),
                        grouped(court.value(Param::PoliticsGarrisonStrength)),
                        signed(court.value(Param::PoliticsTaxgiftMood)),
                        signed(court.value(Param::PoliticsGovernorSettleMood)),
                    )),
                    vec![
                        answer("Truppen aus dem Nachbarn", Answer::Troops, true),
                        answer("Abgaben senken", Answer::LowerDues, true),
                        answer("Statthalter machen lassen", Answer::Delegate, true),
                    ],
                ),
                ReportKind::Shortage(good) => line(
                    format!("Mangel auf {name}: {} fehlt", good.label()),
                    Some(format!(
                        "Sektor {}. Aus dem Kernsektor liefern: {} {} vom Herrschersitz, dort weniger Ertrag. An der Börse kaufen: teuer, aber sofort, sobald die Börse offen ist.",
                        report.sector,
                        grouped(court.value(Param::PoliticsDelivery)),
                        good.label()
                    )),
                    vec![
                        answer("Aus dem Kernsektor liefern", Answer::Deliver, true),
                        button("An der Börse kaufen", "open", "boerse", true),
                    ],
                ),
            },
            true,
        ));
    }
    vec![section("MELDUNGEN AUS FERNEN SEKTOREN", lines)]
}

fn sectors_page(court: &Court<'_>) -> Vec<Section> {
    let stored = realm(&court.world, court.player);
    let mut sections = Vec::new();
    for (index, sector) in stored.sectors.iter().enumerate() {
        sections.push(sector_section(court, index, sector));
    }
    let seat_place = court.seat();
    let loose: Vec<Place> = court
        .worlds()
        .into_iter()
        .filter(|place| stored.sector_of(*place).is_none() && Some(*place) != seat_place)
        .collect();
    sections.push(section(
        "WELTEN OHNE SEKTOR",
        vec![line(
            if loose.is_empty() {
                "Jede Welt außer dem Herrschersitz liegt in einem Sektor.".to_owned()
            } else {
                court.bundled(&loose)
            },
            Some(format!(
                "Ein Statthalter trägt {} Punkte Verwaltung; eine Welt unter Statthalter wiegt {}, unter Volksherrschaft {}, unter Tyrannei {}.",
                halves(court, court.value(Param::PoliticsCarryPerson)),
                halves(court, court.value(Param::PoliticsLoadWorld)),
                halves(court, court.value(Param::PoliticsLoadPeople)),
                halves(court, court.value(Param::PoliticsLoadTyranny)),
            )),
            vec![button("Neuer Sektor aus diesen Welten", SECTOR, "", !loose.is_empty())],
        )],
    ));
    sections
}

fn sector_section(court: &Court<'_>, index: usize, sector: &polis_core::politics::Sector) -> Section {
    let load = sector.load(
        |spot| {
            (
                polity(&court.world, spot),
                polis_core::politics::unruly(&court.world, spot),
            )
        },
        court.settings,
        court.moment,
    );
    let share = sector.output_share(load, court.settings, court.moment);
    let worlds = court.bundled(&sector.worlds);
    let governor = sector.governor.as_ref().map_or_else(
        || "Statthalter: keiner. Der Sektor läuft nur zur Hälfte.".to_owned(),
        |person| {
            format!(
                "Statthalter: {} · {} · Treue {}",
                person.name,
                person
                    .traits
                    .iter()
                    .map(|item| item.label())
                    .collect::<Vec<_>>()
                    .join(", "),
                person.loyalty_at(court.settings, court.moment)
            )
        },
    );
    let &[focus_name, meaning, gain, price] = sector.focus.texts() else {
        return section(&sector.name.to_uppercase(), Vec::new());
    };
    let throttle = polis_core::universe::PER_MILLE - share;
    let lines = vec![
        line(governor, Some(format!("Welten: {worlds}")), Vec::new()),
        line(
            if sector.free_hand {
                "Der Statthalter entscheidet selbst und meldet nur das Ergebnis."
            } else {
                "Jede Meldung des Sektors kommt zu dir."
            },
            None,
            vec![button(
                if sector.free_hand { "Freie Hand" } else { "Fragt dich" },
                HAND,
                index.to_string(),
                true,
            )],
        ),
        line(
            format!("Schwerpunkt: {focus_name}"),
            Some(format!("{meaning}: {gain}, aber: {price}.")),
            Focus::ALL
                .iter()
                .map(|focus| {
                    button(
                        focus.texts()[0],
                        FOCUS,
                        format!("{index}:{}", focus.code()),
                        *focus != sector.focus,
                    )
                })
                .collect(),
        ),
        warned(
            line(
                format!(
                    "Last {} · Verwaltung {}",
                    halves(court, load.load),
                    halves(court, load.carried)
                ),
                Some(if throttle > 0 {
                    format!(
                        "Ertrag gedrosselt um {} ‰; die Stimmung der Welten sinkt um {} je halben Punkt Überlast.",
                        throttle,
                        court.value(Param::PoliticsOverloadMood).unsigned_abs()
                    )
                } else {
                    "Ertrag voll: der Statthalter trägt die Last.".to_owned()
                }),
                Vec::new(),
            ),
            throttle > 0,
        ),
    ];
    section(&sector.name.to_uppercase(), lines)
}

/// Load units as shown points with a remainder: 3, 3 1/2.
fn halves(court: &Court<'_>, value: i64) -> String {
    let scale = court.value(Param::PoliticsLoadScale).max(1);
    let whole = value / scale;
    let rest = value % scale;
    if rest == 0 {
        whole.to_string()
    } else {
        format!("{whole} {rest}/{scale}")
    }
}

/// What the client asked of the empire overview: `seite:<n>` (from 1), and
/// after it `:<column>:auf` or `:<column>:ab` when it sorted.
struct TableRequest {
    page: usize,
    order: Option<(String, bool)>,
}

fn table_request(argument: Option<&str>) -> Option<TableRequest> {
    let Some(argument) = argument.filter(|text| !text.is_empty()) else {
        return Some(TableRequest { page: 1, order: None });
    };
    let mut parts = argument.split(':');
    if parts.next()? != "seite" {
        return None;
    }
    let page = parts.next()?.parse::<usize>().ok().filter(|page| *page > 0)?;
    let order = match (parts.next(), parts.next()) {
        (None, _) => None,
        (Some(key), Some("auf")) => Some((key.to_owned(), true)),
        (Some(key), Some("ab")) => Some((key.to_owned(), false)),
        _ => return None,
    };
    parts.next().is_none().then_some(TableRequest { page, order })
}

fn cell_order(left: &Value, right: &Value) -> std::cmp::Ordering {
    match (left.as_i64(), right.as_i64()) {
        (Some(first), Some(second)) => first.cmp(&second),
        _ => left
            .as_str()
            .unwrap_or_default()
            .to_lowercase()
            .cmp(&right.as_str().unwrap_or_default().to_lowercase()),
    }
}

/// The empire overview: one page of the worlds, sorted as asked, with the
/// sums over every world (hundreds of worlds do not travel at once).
fn table(court: &Court<'_>, argument: Option<&str>) -> Option<Value> {
    let request = table_request(argument)?;
    let valid = Rates::valid_at(court.settings, court.moment);
    let seat_place = court.seat();
    let columns = [
        ("einwohner", "Einwohner", Some("sum")),
        ("stimmung", "Stimmung", Some("mean")),
        ("form", "Form", None),
        ("adamant", "Adamant/h", Some("sum")),
        ("psikristall", "Psikristall/h", Some("sum")),
        ("promethium", "Promethium/h", Some("sum")),
        ("sitz", "Sitz", None),
        ("sektor", "Sektor", None),
    ];
    let stored = realm(&court.world, court.player);
    if let Some((key, _)) = &request.order
        && !columns.iter().any(|(column, _, _)| column == key)
    {
        return None;
    }
    let mut rows: Vec<Value> = court
        .worlds()
        .into_iter()
        .filter_map(|place| {
            let planet = court.world.universe.planets.get(&place)?;
            let entry = polity(&court.world, place);
            let kept = polis_core::politics::output_share(&court.world, court.settings, court.moment, place);
            let tick = planet.clone().step(&valid.kept(kept));
            let rate = |good: Good| court.per_hour(tick.made.get(&good).copied().unwrap_or(0));
            Some(json!({
                "name": planet.name,
                "open": format!("{}:ueber", court.handle(place)),
                "cells": {
                    "einwohner": entry.people,
                    "stimmung": court.mood(place),
                    "form": entry.form.label(),
                    "adamant": rate(Good::Adamant),
                    "psikristall": rate(Good::Psikristall),
                    "promethium": rate(Good::Promethium),
                    "sitz": if Some(place) == seat_place { "Sitz" } else { "" },
                    "sektor": stored.sector_of(place).map_or("", |index| stored.sectors[index].name.as_str()),
                },
                "critical": court.mood(place) < court.value(Param::PoliticsDemandMood),
            }))
        })
        .collect();
    let total = rows.len();
    let mut sums = serde_json::Map::new();
    for (key, _, kind) in &columns {
        let amount: i64 = rows.iter().filter_map(|entry| entry["cells"][*key].as_i64()).sum();
        match *kind {
            Some("sum") => sums.insert((*key).to_owned(), json!(amount)),
            Some(_) => {
                let worlds = i64::try_from(total).unwrap_or(1).max(1);
                sums.insert((*key).to_owned(), json!(amount.div_euclid(worlds)))
            }
            None => None,
        };
    }
    if let Some((key, up)) = &request.order {
        rows.sort_by(|left, right| {
            let order = cell_order(&left["cells"][key.as_str()], &right["cells"][key.as_str()]);
            (if *up { order } else { order.reverse() }).then_with(|| cell_order(&left["name"], &right["name"]))
        });
    }
    let page_rows = usize::try_from(court.value(Param::PoliticsTablePageRows))
        .unwrap_or(1)
        .max(1);
    let pages = total.div_ceil(page_rows).max(1);
    let page = request.page.min(pages);
    let shown: Vec<Value> = rows.into_iter().skip((page - 1) * page_rows).take(page_rows).collect();
    Some(json!({
        "title": "Reichsübersicht",
        "table": {
            "columns": columns
                .iter()
                .map(|(key, label, kind)| match kind {
                    Some(sum) => json!({ "key": key, "label": label, "sum": sum }),
                    None => json!({ "key": key, "label": label }),
                })
                .collect::<Vec<_>>(),
            "rows": shown,
            "page": page,
            "pages": pages,
            "page_rows": page_rows,
            "total": total,
            "sums": sums,
            "sort": request.order.map(|(key, up)| json!({ "key": key, "up": up })),
        },
    }))
}

/// The command of an action in a window of politics.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let court = court_of(viewer);
    let player = viewer.seat;
    let order = |order| Ok(Command::Politics { player, order });
    let world_and = |argument: &str| -> Result<(Place, String), String> {
        let (handle, rest) = argument.split_once(':').unwrap_or((argument, ""));
        let place = court
            .place(handle)
            .ok_or_else(|| "Diese Welt gehört dir nicht".to_owned())?;
        Ok((place, rest.to_owned()))
    };
    let office = || Office::from_code(action.argument).ok_or_else(|| format!("Unbekannter Sitz: {}", action.argument));
    Some(match action.name {
        ENACT => {
            let (code, option) = action.argument.split_once(':').unwrap_or((action.argument, ""));
            match (Law::from_code(code), option.parse::<usize>()) {
                (Some(statute), Ok(option)) => order(Order::Enact { statute, option }),
                _ => Err(format!("Unbekanntes Gesetz: {}", action.argument)),
            }
        }
        SEAT => world_and(action.argument).and_then(|(target, _)| order(Order::MoveSeat { target })),
        FORM => world_and(action.argument).and_then(|(place, code)| {
            let form = Form::from_code(&code).ok_or_else(|| format!("Unbekannte Form: {code}"))?;
            order(Order::ChangeForm { world: place, form })
        }),
        MEASURE => world_and(action.argument).and_then(|(place, code)| {
            let measure = Measure::from_code(&code).ok_or_else(|| format!("Unbekannte Maßnahme: {code}"))?;
            order(Order::Measure { world: place, measure })
        }),
        ANSWER => world_and(action.argument).and_then(|(place, code)| {
            let answer = Answer::from_code(&code).ok_or_else(|| format!("Unbekannte Antwort: {code}"))?;
            order(Order::Answer { world: place, answer })
        }),
        FOLLOW => office().and_then(|found| order(Order::Follow { office: found })),
        DEFER => office().and_then(|found| order(Order::Defer { office: found })),
        SILENCE => office().and_then(|found| order(Order::Silence { office: found })),
        APPOINT => office().and_then(|found| order(Order::Appoint { office: found })),
        FOCUS => {
            let (index, code) = action.argument.split_once(':').unwrap_or((action.argument, ""));
            match (index.parse::<usize>(), Focus::from_code(code)) {
                (Ok(sector), Some(focus)) => order(Order::SetFocus { sector, focus }),
                _ => Err(format!("Unbekannter Schwerpunkt: {}", action.argument)),
            }
        }
        HAND => match action.argument.parse::<usize>() {
            Ok(sector) => {
                let free = realm(&court.world, player)
                    .sectors
                    .get(sector)
                    .is_some_and(|found| !found.free_hand);
                order(Order::FreeHand { sector, free })
            }
            Err(_) => Err(format!("Unbekannter Sektor: {}", action.argument)),
        },
        SECTOR => {
            let stored = realm(&court.world, player);
            let seat_place = court.seat();
            let worlds: Vec<Place> = court
                .worlds()
                .into_iter()
                .filter(|place| stored.sector_of(*place).is_none() && Some(*place) != seat_place)
                .collect();
            let name = worlds
                .first()
                .map_or_else(|| "Sektor".to_owned(), |first| format!("Sektor {}", court.name(*first)));
            order(Order::CutSector { name, worlds })
        }
        _ => return None,
    })
}

/// The notices of politics for the band.
#[must_use]
pub fn notices(round: &Round, seat_player: PlayerId) -> Vec<Notice> {
    let court = Court {
        world: round.world_now(),
        settings: &round.settings,
        moment: round.game_time(),
        player: seat_player,
    };
    if !court.world.players.contains_key(&seat_player) {
        return Vec::new();
    }
    let stored = realm(&court.world, seat_player);
    let mut found = Vec::new();
    for place in court.worlds() {
        let name = court.name(place);
        let handle = court.handle(place);
        match polity(&court.world, place).situation {
            Some(Situation::Uprising { deadline, .. }) => found.push(Notice {
                key: format!("politik:aufstand:{handle}"),
                sheet: Sheet::Needs,
                decision: true,
                urgent: true,
                title: format!("Aufstand auf {name}"),
                stake: "Sonst: −40 % Lager, der Aufstand weitet sich aus.".to_owned(),
                deadline: Some(deadline),
                happened: None,
                window: Some(format!("aufstand:{handle}")),
                category: Some("Politik".to_owned()),
                ..Notice::default()
            }),
            Some(Situation::Demand { deadline, .. }) if stored.sector_of(place).is_none() => found.push(Notice {
                key: format!("politik:forderung:{handle}"),
                sheet: Sheet::Needs,
                decision: true,
                urgent: false,
                title: format!("Forderung von {name}"),
                stake: format!(
                    "Sonst: ein Aufstand, wenn die Stimmung unter {} bleibt.",
                    court.value(Param::PoliticsUprisingMood)
                ),
                deadline: Some(deadline),
                happened: None,
                window: Some(format!("forderung:{handle}")),
                category: Some("Politik".to_owned()),
                ..Notice::default()
            }),
            _ => {}
        }
    }
    let reports = reports_of(&court);
    if !reports.is_empty() {
        let deadline = reports
            .iter()
            .filter_map(|report| match report.kind {
                ReportKind::Unrest(deadline) => Some(deadline),
                ReportKind::Shortage(_) => None,
            })
            .min();
        found.push(Notice {
            key: "politik:meldungen".to_owned(),
            sheet: Sheet::Needs,
            decision: true,
            urgent: false,
            title: format!("Meldungen aus fernen Sektoren ({})", reports.len()),
            stake: "Sonst: Unruhen werden zum Aufstand, Mangel kostet Ertrag.".to_owned(),
            deadline,
            happened: None,
            window: Some("reich:meldungen".to_owned()),
            category: Some("Politik".to_owned()),
            ..Notice::default()
        });
    }
    let proposals = Office::ALL
        .iter()
        .filter(|office| orders::proposal(&court.world, court.settings, court.moment, seat_player, **office).is_some())
        .count();
    if proposals > 0 {
        found.push(Notice {
            key: "politik:rat".to_owned(),
            sheet: Sheet::Needs,
            decision: false,
            urgent: false,
            title: format!("Was nicht eilt, führt der Rat: {proposals} Vorschläge"),
            stake: "Du kannst jeden Vorschlag ansehen, tun oder auf später legen.".to_owned(),
            deadline: None,
            happened: None,
            window: Some("rat".to_owned()),
            category: Some("Politik".to_owned()),
            ..Notice::default()
        });
    }
    found
}

/// What the log says of an advisor who left.
fn left_text(actor: &str, person: &str, office: Office, rebelled: bool, defected: bool) -> String {
    if defected {
        format!(
            "{person} ({}) läuft zu Kaltmark über und verlässt den Hof von {actor}",
            office.label()
        )
    } else {
        format!(
            "{person} ({}) {} den Hof von {actor}",
            office.label(),
            if rebelled {
                "rebelliert und verlässt"
            } else {
                "verlässt"
            }
        )
    }
}

/// The action and the German sentence of a deed of politics for the log.
#[must_use]
pub fn describe(round: &Round, player: PlayerId, deed: &Deed) -> (&'static str, String) {
    let actor = round.name_of(player);
    let name = |place: &Place| {
        round
            .world
            .universe
            .planets
            .get(place)
            .map_or_else(|| place.to_string(), |planet| planet.name.clone())
    };
    match deed {
        Deed::Enacted { statute, option, cost } => (
            "Gesetz",
            format!(
                "{actor} setzt {}: {} (Unmut {})",
                statute.label(),
                statute.options().get(*option).copied().unwrap_or_default(),
                cost
            ),
        ),
        Deed::SeatMoved { from, target } => (
            "Herrschersitz",
            format!(
                "{actor} verlegt den Herrschersitz von {} nach {}",
                name(from),
                name(target)
            ),
        ),
        Deed::FormChanged { world, form } => (
            "Herrschaftsform",
            format!("{actor} gibt {} die Form {}", name(world), form.label()),
        ),
        Deed::Answered { world, answer, settled } => (
            "Antwort",
            format!(
                "{actor} antwortet {}: {} ({})",
                name(world),
                answer.code(),
                if *settled { "erledigt" } else { "nicht erledigt" }
            ),
        ),
        Deed::Measured { world, measure } => ("Maßnahme", format!("{actor}: {} auf {}", measure.label(), name(world))),
        Deed::Followed { office } => ("Rat", format!("{actor} folgt dem Vorschlag: {}", office.label())),
        Deed::Deferred { office, offended } => (
            "Rat",
            format!(
                "{actor} legt den Vorschlag auf später: {}{}",
                office.label(),
                if *offended { ", gekränkt" } else { "" }
            ),
        ),
        Deed::Silenced { office } => ("Rat", format!("{actor}: {} schlägt nichts mehr vor", office.label())),
        Deed::Appointed { office, name: person } => {
            ("Rat", format!("{actor} setzt {person} als {} ein", office.label()))
        }
        Deed::Left {
            office,
            name: person,
            rebelled,
            defected,
        } => ("Rat", left_text(&actor, person, *office, *rebelled, *defected)),
        Deed::SectorCut {
            name: sector,
            worlds,
            governor,
        } => (
            "Sektor",
            format!("{actor} bildet {sector} mit {worlds} Welten unter {governor}"),
        ),
        Deed::FocusSet { sector, focus } => (
            "Sektor",
            format!(
                "{actor} setzt den Schwerpunkt von Sektor {} auf {}",
                sector + 1,
                focus.texts()[0]
            ),
        ),
        Deed::FreeHandSet { sector, free } => (
            "Sektor",
            format!(
                "{actor}: Sektor {} {}",
                sector + 1,
                if *free { "hat freie Hand" } else { "fragt wieder" }
            ),
        ),
        Deed::DemandRaised { world } => ("Forderung", format!("{} fordert Mitsprache von {actor}", name(world))),
    }
}

/// The cause label is part of the chronicle; kept here so the log and the
/// windows name it alike.
#[must_use]
pub fn cause_label(cause: Cause) -> &'static str {
    cause.label()
}

#[cfg(test)]
mod tests {
    use polis_core::politics::Office;
    use polis_core::{EventKind, PlayerId};
    use serde_json::Value;

    use super::*;
    use crate::game::Round;
    use crate::game::seeds::politics::{SCENARIOS, round_for_tests};

    const LEA: PlayerId = PlayerId(1);

    fn viewer(round: &Round) -> Viewer<'_> {
        Viewer { round, seat: LEA }
    }

    fn keys(round: &Round) -> Vec<String> {
        let court = court_of(viewer(round));
        let mut every: Vec<String> = [
            "politik",
            "politik:gesetze",
            "politik:welten",
            "rat",
            "reich",
            "reich:meldungen",
            "reich:sektoren",
            "tabellen",
            "gz:flut",
        ]
        .iter()
        .map(|key| (*key).to_owned())
        .collect();
        every.extend(Office::ALL.iter().map(|office| format!("rat:{}", office.code())));
        every.extend(Law::ALL.iter().map(|statute| format!("gz:{}", statute.code())));
        for place in court.worlds() {
            every.push(format!("forderung:{}", court.handle(place)));
            every.push(format!("aufstand:{}", court.handle(place)));
        }
        every
    }

    fn buttons(value: &Value) -> Vec<(String, String, bool)> {
        let mut found = Vec::new();
        for section in value["sections"].as_array().into_iter().flatten() {
            for row in section["lines"].as_array().into_iter().flatten() {
                for pressed in row["buttons"].as_array().into_iter().flatten() {
                    found.push((
                        pressed["name"].as_str().unwrap_or_default().to_owned(),
                        pressed["argument"].as_str().unwrap_or_default().to_owned(),
                        pressed["enabled"].as_bool().unwrap_or_default(),
                    ));
                }
            }
        }
        found
    }

    fn text(round: &Round, key: &str) -> String {
        view(viewer(round), key, None).unwrap().to_string()
    }

    #[test]
    fn every_window_of_every_scenario_renders_and_every_button_acts() {
        let mut deeds = 0;
        for scenario in SCENARIOS {
            let round = round_for_tests(scenario);
            for key in keys(&round) {
                let shown = view(viewer(&round), &key, None).unwrap_or_else(|| panic!("{scenario} {key}"));
                for (name, argument, enabled) in buttons(&shown) {
                    let pressed = action(
                        viewer(&round),
                        Action {
                            window: &key,
                            name: &name,
                            argument: &argument,
                        },
                    );
                    let Some(outcome) = pressed else {
                        assert!(["open", "dtopen", "lgo", "p6wgo"].contains(&name.as_str()), "{name}");
                        continue;
                    };
                    let command = outcome.unwrap_or_else(|error| panic!("{scenario} {key} {name}:{argument}: {error}"));
                    let mut world = World::clone(&round.world_now());
                    if let (true, Ok(events)) = (enabled, world.apply(&round.settings, GameMs(0), &command)) {
                        for event in &events {
                            if let EventKind::Politics { player, deed } = &event.kind {
                                let (kind, line) = describe(&round, *player, deed);
                                assert!(!kind.is_empty() && line.contains("Lea") || !line.is_empty());
                                deeds += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(deeds > 50, "{deeds}");
    }

    #[test]
    fn the_scenarios_show_what_they_are_about() {
        let round = round_for_tests("aufstand");
        let court = court_of(viewer(&round));
        let golgatha = court
            .worlds()
            .into_iter()
            .find(|place| court.name(*place) == "Golgatha")
            .unwrap();
        let handle = court.handle(golgatha);
        assert!(text(&round, &format!("aufstand:{handle}")).contains("Stärke der Aufständischen"));
        assert!(notices(&round, LEA).iter().any(|notice| notice.urgent));
        let round = round_for_tests("forderung");
        assert!(text(&round, &format!("forderung:{handle}")).contains("Das geschieht"));
        let round = round_for_tests("sektor-statthalter");
        assert!(text(&round, "reich:sektoren").contains("Statthalter"));
        assert!(text(&round, "tabellen").contains("Golgatha"));
        let round = round_for_tests("meldungen");
        assert!(
            notices(&round, LEA)
                .iter()
                .any(|notice| notice.title.contains("Meldungen"))
        );
        let round = round_for_tests("gesetzesflut");
        assert!(text(&round, "gz:flut").contains("Gesetz"));
    }

    #[test]
    fn a_republic_world_shows_its_elected_governor_and_a_feast_that_fades() {
        let mut round = round_for_tests("fest");
        let court = court_of(viewer(&round));
        let nox = court
            .worlds()
            .into_iter()
            .find(|place| court.name(*place) == "Nox")
            .unwrap();
        let handle = court.handle(nox);
        drop(court);
        let shown = text(&round, "politik:welten");
        assert!(shown.contains("Herrschaftsform: Republik"), "{shown}");
        assert!(shown.contains("Statthalter gewählt von den Bürgern ("), "{shown}");
        assert!(shown.contains("Fest auf Nox ausrichten"), "{shown}");
        assert!(!shown.contains("klingt ab"), "{shown}");
        let pressed = action(
            viewer(&round),
            Action {
                window: "politik:welten",
                name: MEASURE,
                argument: &format!("{handle}:fest"),
            },
        );
        let Some(Ok(command)) = pressed else {
            panic!("{pressed:?}")
        };
        let settings = round.settings.clone();
        round.world.apply(&settings, GameMs(0), &command).unwrap();
        let weight = orders::feast_weight(&round.world, &settings, GameMs(0), nox);
        assert!(weight > settings.value(Param::PoliticsFeastMood, GameMs(0)));
        let shown = text(&round, "politik:welten");
        let fade = settings.value(Param::PoliticsMemoryFadeWeeks, GameMs(0))
            * settings.value(Param::PoliticsWeekMs, GameMs(0));
        assert!(shown.contains("Fest: Stimmung +"), "{shown}");
        assert!(shown.contains(&format!("klingt ab {}", in_label(fade))), "{shown}");
        round.clock.frozen = Some(GameMs(fade));
        assert!(!text(&round, "politik:welten").contains("klingt ab"), "faded");
    }

    fn moods_of(table: &Value) -> Vec<i64> {
        table["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["cells"]["stimmung"].as_i64().unwrap())
            .collect()
    }

    fn page_of(round: &Round, argument: Option<&str>) -> Value {
        view(viewer(round), "tabellen", argument).unwrap()["table"].clone()
    }

    #[test]
    fn the_overview_sends_one_sorted_page_with_the_sums_of_every_world() {
        let mut round = round_for_tests("hunderte-welten");
        round
            .settings
            .change(Param::PoliticsTablePageRows, 40, GameMs(0), false)
            .unwrap();
        let first = page_of(&round, None);
        assert_eq!(first["total"], 300);
        assert_eq!(
            (
                first["page"].clone(),
                first["pages"].clone(),
                first["page_rows"].clone()
            ),
            (json!(1), json!(8), json!(40))
        );
        assert_eq!(first["rows"].as_array().unwrap().len(), 40);
        let last = page_of(&round, Some("seite:8"));
        assert_eq!(last["rows"].as_array().unwrap().len(), 20);
        assert_eq!(page_of(&round, Some("seite:99"))["page"], 8);
        let people: i64 = (1..=8)
            .flat_map(|number| {
                let page = page_of(&round, Some(&format!("seite:{number}")));
                page["rows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| row["cells"]["einwohner"].as_i64().unwrap())
                    .collect::<Vec<_>>()
            })
            .sum();
        assert_eq!(first["sums"]["einwohner"], people);
        let moods: Vec<i64> = (1..=8)
            .flat_map(|number| moods_of(&page_of(&round, Some(&format!("seite:{number}")))))
            .collect();
        assert_eq!(
            first["sums"]["stimmung"].as_i64().unwrap(),
            moods.iter().sum::<i64>() / 300
        );
        assert!(
            moods.iter().any(|mood| *mood > 0),
            "a mean of moods that are all zero would prove nothing"
        );
        // behind the bundled sectors, every world names its sector here
        let sectored = (1..=8)
            .flat_map(|number| {
                let page = page_of(&round, Some(&format!("seite:{number}:sektor:ab")));
                page["rows"].as_array().unwrap().clone()
            })
            .filter(|row| {
                row["cells"]["sektor"]
                    .as_str()
                    .is_some_and(|name| name.starts_with("Sektor "))
            })
            .count();
        assert_eq!(sectored, 296);
        assert!(first["sums"].get("form").is_none());
        assert!(first["sort"].is_null());
        let mut sorted = page_of(&round, Some("seite:1:stimmung:ab"));
        assert_eq!(sorted["sort"], json!({ "key": "stimmung", "up": false }));
        let down = moods_of(&sorted);
        assert!(down.windows(2).all(|pair| pair[0] >= pair[1]));
        sorted = page_of(&round, Some("seite:1:stimmung:auf"));
        let up = moods_of(&sorted);
        assert!(up.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_ne!(up, down);
        let named = page_of(&round, Some("seite:1:form:auf"));
        let forms: Vec<String> = named["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["cells"]["form"].as_str().unwrap().to_lowercase())
            .collect();
        assert!(forms.windows(2).all(|pair| pair[0] <= pair[1]));
        for bad in [
            "seite:0",
            "seite:x",
            "blatt:1",
            "seite:1:nirgends:auf",
            "seite:1:stimmung:quer",
            "seite:1:stimmung:auf:mehr",
        ] {
            assert!(view(viewer(&round), "tabellen", Some(bad)).is_none(), "{bad}");
        }
        assert_eq!(page_of(&round, Some(""))["page"], 1);
    }

    #[test]
    fn the_sectors_name_a_few_worlds_and_count_the_rest() {
        let round = round_for_tests("hunderte-welten");
        let shown = text(&round, "reich:sektoren");
        assert_eq!(shown.matches("SEKTOR ").count(), 6);
        assert!(shown.contains(" und 47 weitere"), "{shown}");
        assert!(shown.contains(" und 43 weitere"), "{shown}");
        let court = court_of(viewer(&round));
        let places = court.worlds();
        assert_eq!(court.bundled(&places[..3]).matches(',').count(), 2);
        assert!(!court.bundled(&places[..3]).contains("weitere"));
        assert!(court.bundled(&places[..4]).ends_with(" und 1 weitere"));
        assert_eq!(court.bundled(&[]), "");
    }

    #[test]
    fn unknown_keys_and_arguments_are_refused() {
        let round = round_for_tests("herrschersitz");
        assert!(view(viewer(&round), "gz:nichts", None).is_none());
        assert!(view(viewer(&round), "nichts:da", None).is_none());
        assert!(view(viewer(&round), "rat:nichts", None).is_none());
        let refused = |name: &str, argument: &str| {
            action(
                viewer(&round),
                Action {
                    window: "politik",
                    name,
                    argument,
                },
            )
        };
        for (name, argument) in [
            (ENACT, "nichts:1"),
            (ENACT, "steuer:x"),
            (SEAT, "nirgends"),
            (FORM, "nirgends:volk"),
            (FOLLOW, "nichts"),
            (FOCUS, "x:erz"),
            (HAND, "x"),
        ] {
            assert!(matches!(refused(name, argument), Some(Err(_))), "{name} {argument}");
        }
        assert!(refused("nichts", "").is_none());
        let stranger = Viewer {
            round: &round,
            seat: PlayerId(9),
        };
        assert!(view(stranger, "politik", None).is_none());
    }
}
