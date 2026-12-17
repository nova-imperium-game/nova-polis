//! The laws of a realm and the flood of laws (§87, §88): four laws of the
//! realm with levels, four laws of the administration that hold or not, and
//! the cost in attitude when too many laws come in a short time.

use polis_config::{GameMs, Param, Settings};

use super::Form;

/// A law of the realm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Law {
    /// „Steuern“: niedrig, normal, hoch.
    Taxes,
    /// „Wehrpflicht“: freiwillig, Pflicht.
    Conscription,
    /// „Handel“: frei, Schutzzoll.
    Trade,
    /// „Recht der Völker“: Recht der Sieger, gleiches Recht.
    Peoples,
    /// „Republik“: Erbfolge, Wahl der Häuser (§91): the houses choose the
    /// next ruler and a will has no force.
    Republic,
    /// Verwaltung: surplus of Promethium to the shipyard sectors.
    PromethiumToShipyards,
    /// Verwaltung: wake the ruler at a large attack.
    WakeOnAttack,
    /// Verwaltung: new worlds are built by the focus of their sector.
    BuildByFocus,
    /// Verwaltung: finds are salvaged quietly.
    QuietSalvage,
}

impl Law {
    /// Every law, the laws of the realm first.
    pub const ALL: &[Law] = &[
        Law::Taxes,
        Law::Conscription,
        Law::Trade,
        Law::Peoples,
        Law::Republic,
        Law::PromethiumToShipyards,
        Law::WakeOnAttack,
        Law::BuildByFocus,
        Law::QuietSalvage,
    ];

    /// The stable code (`data-a`, window keys `gz:<code>`).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Law::Taxes => "steuer",
            Law::Conscription => "wehr",
            Law::Trade => "zoll",
            Law::Peoples => "recht",
            Law::Republic => "republik",
            Law::PromethiumToShipyards => "pr",
            Law::WakeOnAttack => "wake",
            Law::BuildByFocus => "build",
            Law::QuietSalvage => "quiet",
        }
    }

    /// The law of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|statute| statute.code() == code)
    }

    /// Whether it is a law of the administration (holds or not, moves no mood).
    #[must_use]
    pub fn administrative(self) -> bool {
        matches!(
            self,
            Law::PromethiumToShipyards | Law::WakeOnAttack | Law::BuildByFocus | Law::QuietSalvage
        )
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Law::Taxes => "Steuern",
            Law::Conscription => "Wehrpflicht",
            Law::Trade => "Handel",
            Law::Peoples => "Recht der Völker",
            Law::Republic => "Republik",
            Law::PromethiumToShipyards => "Überschuss an Promethium geht an Sektoren mit Schwerpunkt Werft",
            Law::WakeOnAttack => "Bei einem großen Angriff werde ich geweckt",
            Law::BuildByFocus => "Neue Welten werden nach dem Schwerpunkt ausgebaut",
            Law::QuietSalvage => "Funde werden still geborgen",
        }
    }

    /// The options; an administrative law has „aus“ and „gilt“.
    #[must_use]
    pub fn options(self) -> &'static [&'static str] {
        match self {
            Law::Taxes => &["niedrig", "normal", "hoch"],
            Law::Conscription => &["freiwillig", "Pflicht"],
            Law::Trade => &["frei", "Schutzzoll"],
            Law::Peoples => &["Recht der Sieger", "gleiches Recht"],
            Law::Republic => &["Erbfolge", "Wahl der Häuser"],
            _ => &["aus", "gilt"],
        }
    }

    /// What each option brings (the study's `LAWS.g`), or what an
    /// administrative law does.
    #[must_use]
    pub fn gains(self) -> &'static [&'static str] {
        match self {
            Law::Taxes => &["−15 % Einnahmen", "keine Wirkung", "+20 % Einnahmen"],
            Law::Conscription => &["keine Wirkung", "+15 % Rüstung, Garnisonen auf allen Welten"],
            Law::Trade => &["+10 % Handel", "+10 % Bautempo, eigene Werften zuerst"],
            Law::Peoples => &[
                "Völker dürfen gezwungen werden",
                "Völker sind Bürger: kein Zwang mehr, +10 % Forschung",
            ],
            Law::Republic => &[
                "Der Erbe folgt; ein Testament bestimmt ihn",
                "Die Häuser wählen den nächsten Herrscher; ein Testament gilt nicht",
            ],
            Law::PromethiumToShipyards => &["Sonst bleibt er liegen, bis die Lager voll sind."],
            Law::WakeOnAttack => &["Auch wenn der Sektor freie Hand hat."],
            Law::BuildByFocus => &["Der Statthalter folgt einem Bauplan, den du einmal festlegst."],
            Law::QuietSalvage => &["Niemand erfährt davon, auch die Gilde nicht."],
        }
    }

    /// The option a new realm starts with.
    #[must_use]
    pub fn start(self) -> usize {
        match self {
            Law::Taxes | Law::PromethiumToShipyards | Law::WakeOnAttack | Law::BuildByFocus => 1,
            Law::Conscription | Law::Trade | Law::Peoples | Law::Republic | Law::QuietSalvage => 0,
        }
    }

    /// The change of mood per level a law of the realm is made harsher.
    #[must_use]
    pub fn mood(self) -> Option<Param> {
        match self {
            Law::Taxes => Some(Param::PoliticsLawTaxesMood),
            Law::Conscription => Some(Param::PoliticsLawConscriptionMood),
            Law::Trade => Some(Param::PoliticsLawTradeMood),
            Law::Peoples => Some(Param::PoliticsLawPeoplesMood),
            Law::Republic => Some(Param::PoliticsLawRepublicMood),
            _ => None,
        }
    }

    /// Whether the houses of a council of estates see their rights touched.
    #[must_use]
    pub fn touches_estates(self) -> bool {
        matches!(self, Law::Taxes | Law::Trade | Law::Conscription)
    }
}

/// A law that was enacted or repealed, as it counts for the flood.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Enactment {
    /// The law.
    pub statute: Law,
    /// The option it was set to.
    pub option: usize,
    /// When.
    pub moment: GameMs,
    /// The attitude it cost.
    pub cost: i64,
    /// Whether it took a law back to its start (a repeal).
    pub repeal: bool,
}

/// How a form of rule takes a flood of laws (§87, table per form).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Temper {
    /// Laws without displeasure.
    pub free: i64,
    /// Displeasure per law beyond.
    pub step: i64,
    /// How much more each further law costs than the one before.
    pub rise: i64,
    /// How long a law counts.
    pub window_ms: i64,
    /// How long a law counts, in weeks.
    pub window_weeks: i64,
    /// How a repeal counts: 1 like any law, −1 calms (takes one out), 2 twice.
    pub repeal: i64,
    /// More laws than this and the people remember the flood longer.
    pub long_after: i64,
    /// How long a law counts in a long flood, in weeks.
    pub long_weeks: i64,
}

/// How strongly a world of `world` form murmurs about a flood when the seat
/// stands under `seat` form, in ‰ of the displeasure (§87, owner 2026-12-10:
/// democracies love democracy). The republic counts as the people here [V].
#[must_use]
pub fn flood_affect(world: Form, seat: Form, settings: &Settings, moment: GameMs) -> i64 {
    let plain = |form| if form == Form::Republic { Form::People } else { form };
    let param = match (plain(world), plain(seat)) {
        (Form::People, Form::People) => Param::PoliticsFloodAffPeoplePeople,
        (Form::People, Form::Estates) => Param::PoliticsFloodAffPeopleEstates,
        (Form::People, Form::Governor) => Param::PoliticsFloodAffPeopleGovernor,
        (Form::People, Form::Tyranny) => Param::PoliticsFloodAffPeopleTyranny,
        (Form::Estates, Form::People) => Param::PoliticsFloodAffEstatesPeople,
        (Form::Estates, Form::Estates) => Param::PoliticsFloodAffEstatesEstates,
        (Form::Estates, Form::Governor) => Param::PoliticsFloodAffEstatesGovernor,
        (Form::Estates, Form::Tyranny) => Param::PoliticsFloodAffEstatesTyranny,
        (Form::Governor, Form::People) => Param::PoliticsFloodAffGovernorPeople,
        (Form::Governor, Form::Estates) => Param::PoliticsFloodAffGovernorEstates,
        (Form::Governor, Form::Governor) => Param::PoliticsFloodAffGovernorGovernor,
        (Form::Governor, Form::Tyranny) => Param::PoliticsFloodAffGovernorTyranny,
        (Form::Tyranny, Form::People) => Param::PoliticsFloodAffTyrannyPeople,
        (Form::Tyranny, Form::Estates) => Param::PoliticsFloodAffTyrannyEstates,
        (Form::Tyranny, Form::Governor) => Param::PoliticsFloodAffTyrannyGovernor,
        (Form::Tyranny | Form::Republic, _) | (_, Form::Republic) => Param::PoliticsFloodAffTyrannyTyranny,
    };
    settings.value(param, moment)
}

impl Temper {
    /// The temper of `form` at `moment`.
    #[must_use]
    pub fn under(form: Form, settings: &Settings, moment: GameMs) -> Self {
        let params = match form {
            Form::People => [
                Param::PoliticsFloodPeopleFree,
                Param::PoliticsFloodPeopleStep,
                Param::PoliticsFloodPeopleRise,
                Param::PoliticsFloodPeopleWindowWeeks,
                Param::PoliticsFloodPeopleRepealWeight,
            ],
            Form::Estates => [
                Param::PoliticsFloodEstatesFree,
                Param::PoliticsFloodEstatesStep,
                Param::PoliticsFloodEstatesRise,
                Param::PoliticsFloodEstatesWindowWeeks,
                Param::PoliticsFloodEstatesRepealWeight,
            ],
            Form::Governor => [
                Param::PoliticsFloodGovernorFree,
                Param::PoliticsFloodGovernorStep,
                Param::PoliticsFloodGovernorRise,
                Param::PoliticsFloodGovernorWindowWeeks,
                Param::PoliticsFloodGovernorRepealWeight,
            ],
            Form::Tyranny => [
                Param::PoliticsFloodTyrannyFree,
                Param::PoliticsFloodTyrannyStep,
                Param::PoliticsFloodTyrannyRise,
                Param::PoliticsFloodTyrannyWindowWeeks,
                Param::PoliticsFloodTyrannyRepealWeight,
            ],
            Form::Republic => [
                Param::PoliticsFloodRepublicFree,
                Param::PoliticsFloodRepublicStep,
                Param::PoliticsFloodRepublicRise,
                Param::PoliticsFloodRepublicWindowWeeks,
                Param::PoliticsFloodRepublicRepealWeight,
            ],
        };
        let [free, step, rise, window, repeal] = params.map(|param| settings.value(param, moment));
        let (long_after, long_weeks) = if form == Form::People {
            (
                settings.value(Param::PoliticsFloodPeopleLongAfter, moment),
                settings.value(Param::PoliticsFloodPeopleLongWindowWeeks, moment),
            )
        } else {
            (i64::MAX, window)
        };
        Self {
            long_after,
            long_weeks,
            free,
            step,
            rise,
            window_ms: window.saturating_mul(settings.value(Param::PoliticsWeekMs, moment)),
            window_weeks: window,
            repeal,
        }
    }

    /// The displeasure of the `ordinal` law in the window (1, 2, …).
    #[must_use]
    pub fn cost(&self, ordinal: i64) -> i64 {
        let beyond = ordinal - self.free;
        if beyond <= 0 {
            return 0;
        }
        (0..beyond).map(|index| self.step + self.rise * index).sum()
    }

    /// This temper, stretched to the long window when more laws than
    /// `long_after` count in the usual one.
    #[must_use]
    pub fn stretched(self, enacted: &[Enactment], moment: GameMs, week_ms: i64) -> Self {
        if self.count(enacted, moment) <= self.long_after || self.long_weeks <= self.window_weeks {
            return self;
        }
        Self {
            window_ms: self.long_weeks.saturating_mul(week_ms),
            window_weeks: self.long_weeks,
            ..self
        }
    }

    /// How many laws count at `moment`.
    #[must_use]
    pub fn count(&self, enacted: &[Enactment], moment: GameMs) -> i64 {
        enacted
            .iter()
            .filter(|done| moment.0 - done.moment.0 < self.window_ms)
            .map(|done| if done.repeal { self.repeal } else { 1 })
            .sum::<i64>()
            .max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_has_the_curve_of_the_study() {
        let settings = Settings::defaults();
        let costs = |form| {
            let temper = Temper::under(form, &settings, GameMs(0));
            (1..=5).map(|nth| temper.cost(nth)).collect::<Vec<_>>()
        };
        assert_eq!(costs(Form::Governor), vec![0, 0, 3, 6, 9]);
        assert_eq!(costs(Form::Estates), vec![0, 3, 6, 9, 12]);
        assert_eq!(costs(Form::People), vec![0, 0, 0, 2, 5]);
        assert_eq!(costs(Form::Tyranny), vec![0, 0, 0, 0, 3]);
        assert_eq!(costs(Form::Republic), vec![0, 0, 3, 7, 12]);
    }

    #[test]
    fn the_people_remember_a_long_flood_longer() {
        let settings = Settings::defaults();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        let done = |index: i64| Enactment {
            statute: Law::Taxes,
            option: 0,
            moment: GameMs(index * week),
            cost: 0,
            repeal: false,
        };
        let people = Temper::under(Form::People, &settings, GameMs(0));
        let long = people.long_after;
        let laws = |count: i64| (0..count).map(done).collect::<Vec<_>>();
        let later = GameMs(people.window_weeks * week + 2 * week);
        let short = people.stretched(&laws(long), later, week);
        assert_eq!(short.window_weeks, people.window_weeks, "five laws are not a flood");
        let flood = laws(long + 1);
        let stretched = people.stretched(&flood, GameMs(week), week);
        assert_eq!(stretched.window_weeks, people.long_weeks);
        assert_eq!(stretched.window_ms, people.long_weeks * week);
        assert!(stretched.count(&flood, later) > people.count(&flood, later));
        let governor = Temper::under(Form::Governor, &settings, GameMs(0));
        assert_eq!(
            governor.stretched(&laws(long + 9), GameMs(week), week).window_weeks,
            governor.window_weeks
        );
    }

    #[test]
    fn the_long_flood_starts_beyond_its_line_and_only_when_longer() {
        let mut settings = Settings::defaults();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        let done = |index: i64| Enactment {
            statute: Law::Taxes,
            option: 0,
            moment: GameMs(index * week),
            cost: 0,
            repeal: false,
        };
        let people = Temper::under(Form::People, &settings, GameMs(0));
        let laws = |count: i64| (0..count).map(done).collect::<Vec<_>>();
        assert_eq!(
            people
                .stretched(&laws(people.long_after), GameMs(week), week)
                .window_weeks,
            people.window_weeks,
            "exactly the line is not yet a flood"
        );
        assert_eq!(
            people
                .stretched(&laws(people.long_after + 1), GameMs(week), week)
                .window_weeks,
            people.long_weeks
        );
        settings
            .change(
                Param::PoliticsFloodPeopleLongWindowWeeks,
                people.window_weeks,
                GameMs(0),
                false,
            )
            .unwrap();
        let same = Temper::under(Form::People, &settings, GameMs(0));
        assert_eq!(same.stretched(&laws(same.long_after + 9), GameMs(week), week), same);
    }

    #[test]
    fn every_pair_of_forms_reads_its_own_number() {
        let mut settings = Settings::defaults();
        let forms = [
            (Form::People, "people"),
            (Form::Estates, "estates"),
            (Form::Governor, "governor"),
            (Form::Tyranny, "tyranny"),
        ];
        let mut marked = 0;
        for (_, world) in forms {
            for (_, seat) in forms {
                let param = Param::from_code(&format!("politics.flood_aff_{world}_{seat}")).unwrap();
                marked += 7;
                settings.change(param, marked, GameMs(0), false).unwrap();
            }
        }
        let mut seen: Vec<i64> = Vec::new();
        for (world, _) in forms {
            for (seat, _) in forms {
                seen.push(flood_affect(world, seat, &settings, GameMs(0)));
            }
        }
        let expected: Vec<i64> = (1..=16).map(|nth| nth * 7).collect();
        assert_eq!(seen, expected, "each pair reads its own number, in order");
    }

    #[test]
    fn a_world_measures_the_flood_by_its_form_against_the_seat() {
        let settings = Settings::defaults();
        let affect = |world, seat| flood_affect(world, seat, &settings, GameMs(0));
        assert_eq!(affect(Form::Governor, Form::Governor), 0);
        assert!(affect(Form::People, Form::Governor) > 0);
        assert!(affect(Form::Estates, Form::Governor) > 0);
        assert!(affect(Form::People, Form::People) < affect(Form::People, Form::Estates));
        assert_eq!(
            affect(Form::Republic, Form::Republic),
            affect(Form::People, Form::People)
        );
        for seat in Form::ALL {
            assert_eq!(affect(Form::Tyranny, *seat), 0, "a tyranny does not murmur");
        }
    }

    #[test]
    fn a_law_counts_in_its_window_and_a_repeal_by_the_form() {
        let settings = Settings::defaults();
        let week = settings.value(Param::PoliticsWeekMs, GameMs(0));
        let done = |weeks, repeal| Enactment {
            statute: Law::Taxes,
            option: 0,
            moment: GameMs(weeks * week),
            cost: 0,
            repeal,
        };
        let list = [done(0, false), done(1, true), done(2, false)];
        let governor = Temper::under(Form::Governor, &settings, GameMs(0));
        assert_eq!(governor.count(&list, GameMs(3 * week)), 3);
        assert_eq!(governor.count(&list, GameMs(8 * week)), 2, "the first fell out");
        let people = Temper::under(Form::People, &settings, GameMs(0));
        assert_eq!(people.count(&list, GameMs(3 * week)), 1, "a repeal calms");
        let tyranny = Temper::under(Form::Tyranny, &settings, GameMs(0));
        assert_eq!(tyranny.count(&list, GameMs(3 * week)), 4, "a repeal is weakness");
    }

    #[test]
    fn codes_are_unique_and_every_option_has_a_gain() {
        for statute in Law::ALL {
            assert_eq!(Law::from_code(statute.code()), Some(*statute));
            assert!(statute.start() < statute.options().len());
            if !statute.administrative() {
                assert_eq!(statute.gains().len(), statute.options().len());
                assert!(statute.mood().is_some());
            }
        }
        assert_eq!(Law::from_code("nichts"), None);
    }

    #[test]
    fn options_and_rights_of_each_law() {
        assert_eq!(Law::Conscription.options(), ["freiwillig", "Pflicht"]);
        assert_eq!(Law::Peoples.options(), ["Recht der Sieger", "gleiches Recht"]);
        assert_eq!(Law::Republic.options(), ["Erbfolge", "Wahl der Häuser"]);
        assert_eq!(Law::QuietSalvage.options(), ["aus", "gilt"]);
        let administrative: Vec<Law> = Law::ALL
            .iter()
            .copied()
            .filter(|statute| statute.administrative())
            .collect();
        assert_eq!(
            administrative,
            [
                Law::PromethiumToShipyards,
                Law::WakeOnAttack,
                Law::BuildByFocus,
                Law::QuietSalvage
            ]
        );
        let estates: Vec<Law> = Law::ALL
            .iter()
            .copied()
            .filter(|statute| statute.touches_estates())
            .collect();
        assert_eq!(estates, [Law::Taxes, Law::Conscription, Law::Trade]);
    }
}
