//! The missions of the game as data: a mission is a chain of steps, a step
//! offers choices, a choice has effects and leads on (ideas section 4, the
//! study's `MIS` in `studie-v3/quellen/jsP.txt`). A new mission is a new
//! entry here, not new rules. Every number is a [`Param`], so the admin
//! panel sets it.

use polis_config::Param;

/// One mission.
#[derive(Debug, PartialEq, Eq)]
pub struct Mission {
    /// The stable code, e.g. `eis`.
    pub code: &'static str,
    /// The title.
    pub title: &'static str,
    /// Where it comes from.
    pub source: &'static str,
    /// The game time after joining at which it is offered; `None` when only
    /// another mission wakes it.
    pub offer_after: Option<Param>,
    /// Whether it may be shared with the guild (section 68: large missions
    /// yes, a mission about one own world no).
    pub shareable: bool,
    /// The first step.
    pub start: &'static str,
    /// The steps.
    pub steps: &'static [Step],
}

/// One step of a mission.
#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    /// The code, unique in the mission.
    pub code: &'static str,
    /// The situation.
    pub text: &'static str,
    /// The choices.
    pub choices: &'static [Choice],
}

/// A choice of a step.
#[derive(Debug, PartialEq, Eq)]
pub struct Choice {
    /// The label of the button.
    pub label: &'static str,
    /// What the player can expect.
    pub expect: &'static str,
    /// What follows.
    pub next: Next,
    /// The choice the speaker takes when the deadline passes.
    pub safe: bool,
    /// What the choice needs, and why it is closed without it.
    pub needs: Option<Condition>,
    /// What the choice does.
    pub effects: &'static [Effect],
}

/// What a choice needs to be open. A condition is data, not code of one
/// mission (decided in issue #331).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// A flag of the journal, and why the choice is closed without it.
    Flag(&'static str, &'static str),
    /// A standing with the main guild of the gates (the Raumfahrergilde) of
    /// at least this number.
    GuildStanding(Param),
    /// An own world hungers; the text says why the choice is closed while
    /// none does.
    Hunger(&'static str),
}

/// What follows a choice.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    /// The next step, at once.
    Step(&'static str),
    /// The next step after a time; the text says what happens meanwhile.
    Wait(&'static str, Param, &'static str),
    /// The mission ends with this outcome.
    End(&'static str),
}

/// What a choice does.
#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    /// Pays Adamant from the capital.
    Pay(Param),
    /// Remembers a flag for later steps.
    Flag(&'static str),
    /// An item into the inventory (`inventory::ITEMS`).
    Item(&'static str),
    /// Standing in the own guild, up.
    Standing(Param),
    /// The standing with the main guild of the gates (the Raumfahrergilde),
    /// up.
    GuildStanding(Param),
    /// Food for the hungriest own world: it loses its Hunger memory, remembers
    /// food with this mood and does not hunger for this many weeks.
    Feed {
        /// The mood of the memory of the food.
        mood: Param,
        /// The weeks without hunger.
        weeks: Param,
    },
    /// Offers another mission.
    Wake(&'static str),
    /// A consequence that stays: title, text, whether it is bad.
    Mark(&'static str, &'static str, bool),
}

const fn choice(label: &'static str, expect: &'static str, next: Next) -> Choice {
    Choice {
        label,
        expect,
        next,
        safe: false,
        needs: None,
        effects: &[],
    }
}

/// Every mission.
pub static MISSIONS: &[Mission] = &[
    Mission {
        code: "eis",
        title: "Das Signal im Eis",
        source: "Fund eines Frachtläufers",
        offer_after: Some(Param::MissionsEisOfferMs),
        shareable: true,
        start: "a",
        steps: &[
            Step {
                code: "a",
                text: "Ein Frachtläufer meldet ein gleichmäßiges Signal unter dem Eis des dritten Mondes von Vesper. Es wiederholt sich wie ein Herzschlag.",
                choices: &[
                    Choice {
                        safe: true,
                        ..choice(
                            "Auspex-Sonde schicken",
                            "Billig und langsam. Niemand riskiert etwas.",
                            Next::Wait("b", Param::MissionsEisProbeMs, "Die Sonde ist unterwegs."),
                        )
                    },
                    Choice {
                        effects: &[Effect::Pay(Param::MissionsEisDrillAdamant), Effect::Flag("eis-bohr")],
                        ..choice(
                            "Bohrtrupp landen",
                            "Kostet Adamant, dafür seid ihr zuerst da.",
                            Next::Wait(
                                "b",
                                Param::MissionsEisDrillMs,
                                "Der Bohrtrupp frisst sich durch das Eis.",
                            ),
                        )
                    },
                    choice(
                        "Nicht beachten",
                        "Die Meldung bleibt liegen. Andere hören das Signal auch.",
                        Next::Step("x"),
                    ),
                ],
            },
            Step {
                code: "b",
                text: "Unter dem Eis liegt eine Sonde, älter als jede bekannte Ruine. Sie läuft noch.",
                choices: &[
                    Choice {
                        needs: Some(Condition::Flag(
                            "eis-bohr",
                            "Dafür brauchst du Leute vor Ort: den Bohrtrupp.",
                        )),
                        effects: &[
                            Effect::Flag("eis-zerlegt"),
                            Effect::Item("kern"),
                            Effect::Mark(
                                "Vorläufer-Kern",
                                "Ein Gegenstand im Inventar. Die Forschung an Antrieben profitiert, sobald es sie gibt.",
                                false,
                            ),
                        ],
                        ..choice(
                            "Bergen und zerlegen",
                            "Ein Vorläufer-Kern ins Inventar. Was die Sonde sagen wollte, erfährst du nie.",
                            Next::Step("c1"),
                        )
                    },
                    Choice {
                        safe: true,
                        effects: &[Effect::Flag("eis-gehoert")],
                        ..choice(
                            "Sprechen lassen",
                            "Du hörst zu. Das dauert, und niemand weiß, was dann geschieht.",
                            Next::Wait(
                                "c2",
                                Param::MissionsEisListenMs,
                                "Die Sonde spricht. Deine Gelehrten schreiben mit.",
                            ),
                        )
                    },
                    Choice {
                        effects: &[
                            Effect::Flag("eis-geteilt"),
                            Effect::Standing(Param::MissionsEisGuildStanding),
                            Effect::Mark(
                                "Finder des Signals",
                                "Mehr Ansehen in der Gilde. Der Fund gehört allen.",
                                false,
                            ),
                        ],
                        ..choice(
                            "Der Gilde melden",
                            "Ansehen in der Gilde. Der Fund gehört dann allen, auch den Falschen.",
                            Next::Step("c3"),
                        )
                    },
                ],
            },
            Step {
                code: "x",
                text: "Zwei Wochen später hat Kaltmark die Sonde geborgen, und er weiß, dass du sie hast liegen lassen.",
                choices: &[Choice {
                    safe: true,
                    effects: &[Effect::Mark(
                        "Verpasster Fund",
                        "Kaltmark hat die Sonde. Seine Antriebe werden besser.",
                        true,
                    )],
                    ..choice(
                        "Hinnehmen",
                        "Die Kette endet. Die Folge bleibt.",
                        Next::End("Kaltmark hat den Fund."),
                    )
                }],
            },
            Step {
                code: "c1",
                text: "Der Kern liegt in deinem Gewölbe. In derselben Nacht verstummen drei gleiche Signale in anderen Galaxien. Etwas hat mitgehört.",
                choices: &[Choice {
                    safe: true,
                    effects: &[
                        Effect::Mark(
                            "Etwas hat es bemerkt",
                            "Das fremde Signal am Rand meldet sich früher.",
                            true,
                        ),
                        Effect::Wake("stimme"),
                    ],
                    ..choice(
                        "Weiter",
                        "Die Kette ruht. Sie kommt wieder.",
                        Next::End("Kern geborgen. Drei Signale sind verstummt."),
                    )
                }],
            },
            Step {
                code: "c2",
                text: "Die Sonde erzählt von Sternen, die erlöschen, einer nach dem anderen, vom Rand her. Dann nennt sie einen Ort und schweigt.",
                choices: &[
                    Choice {
                        safe: true,
                        effects: &[
                            Effect::Flag("bruchstueck-geheim"),
                            Effect::Mark("Bruchstück I: Die erlöschenden Sterne", "Nur du kennst den Ort.", false),
                            Effect::Wake("stimme"),
                        ],
                        ..choice(
                            "Für dich behalten",
                            "Nur du kennst den Ort.",
                            Next::End("Erstes Bruchstück, geheim."),
                        )
                    },
                    Choice {
                        effects: &[
                            Effect::Flag("bruchstueck-offen"),
                            Effect::Mark(
                                "Bruchstück I: Die erlöschenden Sterne",
                                "Veröffentlicht. Dein Wort wiegt im Herold mehr.",
                                false,
                            ),
                            Effect::Wake("stimme"),
                        ],
                        ..choice(
                            "Im Herold veröffentlichen",
                            "Alle lesen es. Wer dir glaubt, sucht mit.",
                            Next::End("Erstes Bruchstück, veröffentlicht."),
                        )
                    },
                ],
            },
            Step {
                code: "c3",
                text: "Die Gilde schickt eine gemeinsame Expedition. Du bekommst deinen Anteil am Wissen. Wer noch, weißt du nicht.",
                choices: &[Choice {
                    safe: true,
                    effects: &[Effect::Wake("stimme")],
                    ..choice(
                        "Weiter",
                        "Die Kette ruht. Sie kommt wieder.",
                        Next::End("Der Fund gehört der Gilde."),
                    )
                }],
            },
        ],
    },
    Mission {
        code: "stimme",
        title: "Die zweite Stimme",
        source: "Folge von „Das Signal im Eis“",
        offer_after: None,
        shareable: true,
        start: "a",
        steps: &[Step {
            code: "a",
            text: "Am Ort, den die Sonde genannt hat, antwortet etwas. Es kennt deinen Namen.",
            choices: &[
                Choice {
                    needs: Some(Condition::Flag("eis-zerlegt", "Du hast keinen Kern.")),
                    effects: &[Effect::Mark(
                        "Leuchtfeuer",
                        "Wer das Signal anpeilt, findet deine Hauptwelt.",
                        true,
                    )],
                    ..choice(
                        "Senden lassen und Wachen aufstellen",
                        "Der Vorteil bleibt. Wer das Signal anpeilt, findet dich.",
                        Next::End("Der Kern sendet weiter."),
                    )
                },
                Choice {
                    needs: Some(Condition::Flag("eis-gehoert", "Du hast der Sonde nicht zugehört.")),
                    effects: &[Effect::Mark(
                        "Bruchstück II: Die Antwort",
                        "Ein zweiter Ort, weit draußen. Eine Expedition dorthin ist möglich.",
                        false,
                    )],
                    ..choice(
                        "Antworten",
                        "Du sendest zurück. Ab hier gibt es kein Zurück.",
                        Next::End("Du hast geantwortet."),
                    )
                },
                Choice {
                    safe: true,
                    effects: &[Effect::Mark(
                        "Es wartet",
                        "Die Frage kommt später wieder, dringender.",
                        true,
                    )],
                    ..choice(
                        "Schweigen",
                        "Du antwortest nicht. Es wartet.",
                        Next::End("Du schweigst."),
                    )
                },
            ],
        }],
    },
    Mission {
        code: "lotse",
        title: "Der Lotse ohne Gilde",
        source: "Ein Fremder an der Börse",
        offer_after: Some(Param::MissionsLotseOfferMs),
        shareable: true,
        start: "a",
        steps: &[
            Step {
                code: "a",
                text: "Ein Navigator ohne Gildenzeichen bietet dir eine Route an, die auf keiner Karte der Raumfahrergilde steht. Er will keinen Lohn, nur Schutz.",
                choices: &[
                    Choice {
                        effects: &[Effect::Mark(
                            "Die stille Route",
                            "Mehr Ertrag im Handel mit der Nachbargalaxie, sobald es Routen gibt.",
                            false,
                        )],
                        ..choice(
                            "Route nehmen, Schutz geben",
                            "Eine Route nur für dich. Die Raumfahrergilde merkt es irgendwann.",
                            Next::Wait(
                                "b",
                                Param::MissionsLotseQuietMs,
                                "Deine ersten Frachter fliegen die Route.",
                            ),
                        )
                    },
                    Choice {
                        safe: true,
                        effects: &[Effect::Mark(
                            "Gunst der Raumfahrergilde",
                            "Halbe Zölle, sobald es Zölle gibt. Freie Navigatoren meiden dich.",
                            false,
                        )],
                        ..choice(
                            "Der Raumfahrergilde ausliefern",
                            "Ihr Dank: halbe Zölle. Er nennt dich beim Abführen einen Feigling.",
                            Next::End("Du hast ihn ausgeliefert."),
                        )
                    },
                    Choice {
                        needs: Some(Condition::GuildStanding(Param::MissionsLotseAskStanding)),
                        effects: &[
                            Effect::GuildStanding(Param::MissionsLotseAskGain),
                            Effect::Mark(
                                "Gesegnete Route",
                                "Die Raumfahrergilde kennt die Route und duldet sie.",
                                false,
                            ),
                        ],
                        ..choice(
                            "Die Raumfahrergilde vorher fragen",
                            "Mehr Ansehen bei der Raumfahrergilde, und sie segnet die Route. Sie fragt nur den, den sie schätzt.",
                            Next::End("Die Gilde segnet die Route."),
                        )
                    },
                    Choice {
                        needs: Some(Condition::Hunger(
                            "Keine deiner Welten hungert gerade. Der Lotse fliegt Nahrung nur dorthin, wo sie fehlt.",
                        )),
                        effects: &[Effect::Feed {
                            mood: Param::MissionsLotseFoodMood,
                            weeks: Param::MissionsLotseFoodWeeks,
                        }],
                        ..choice(
                            "Ihn Nahrung fliegen lassen",
                            "Die am stärksten hungernde Welt wird satt und hungert eine Weile nicht. Die Route bleibt unbesprochen.",
                            Next::End("Der Lotse bringt Nahrung."),
                        )
                    },
                ],
            },
            Step {
                code: "b",
                text: "Die Route trägt. Dann steht ein Gesandter der Raumfahrergilde vor dir: Jemand hat geredet. Sie verlangen den Lotsen und die Route.",
                choices: &[
                    Choice {
                        effects: &[Effect::Mark(
                            "Geheime Route",
                            "Der Vorteil bleibt, bis ein Berater mit Wissen darüber den Hof verlässt.",
                            false,
                        )],
                        ..choice(
                            "Leugnen",
                            "Hält, solange keiner deiner Berater redet.",
                            Next::End("Du leugnest."),
                        )
                    },
                    Choice {
                        safe: true,
                        effects: &[Effect::Mark(
                            "Eine Passage mit deinem Namen",
                            "Ein Anteil an jedem Zoll der Route, sobald es Zölle gibt.",
                            false,
                        )],
                        ..choice(
                            "Die Route mit der Gilde teilen",
                            "Sie wird offiziell. Du bekommst einen Anteil an jedem Zoll.",
                            Next::End("Die Route ist offiziell."),
                        )
                    },
                    Choice {
                        effects: &[Effect::Mark(
                            "Gesperrte Routen",
                            "Die Raumfahrergilde sperrt dir ihre Routen, sobald es Tore gibt.",
                            true,
                        )],
                        ..choice(
                            "Den Gesandten festsetzen",
                            "Offener Bruch mit der Raumfahrergilde.",
                            Next::End("Bruch mit der Raumfahrergilde."),
                        )
                    },
                ],
            },
        ],
    },
];

/// The mission with `code`.
#[must_use]
pub fn mission(code: &str) -> Option<&'static Mission> {
    MISSIONS.iter().find(|mission| mission.code == code)
}

impl Mission {
    /// The step with `code`.
    #[must_use]
    pub fn step(&self, code: &str) -> Option<&'static Step> {
        self.steps.iter().find(|step| step.code == code)
    }
}

/// An item of the inventory.
#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    /// The code.
    pub code: &'static str,
    /// The name.
    pub name: &'static str,
    /// The kind: weapon, shield, knowledge, mission item.
    pub kind: &'static str,
    /// Where such an item comes from.
    pub text: &'static str,
}

/// Every item the missions can give.
pub static ITEMS: &[Item] = &[Item {
    code: "kern",
    name: "Vorläufer-Kern",
    kind: "Fundstück",
    text: "Aus der Sonde im Eis von Vesper. Er sendet leise weiter.",
}];

/// The item with `code`.
#[must_use]
pub fn item(code: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Per choice: the number of effects and whether it needs a flag.
    type Shape = (usize, bool);

    /// What each choice does and needs, so a lost effect or condition shows.
    const SHAPE: &[(&str, &str, &[Shape])] = &[
        ("eis", "a", &[(0, false), (2, false), (0, false)]),
        ("eis", "b", &[(3, true), (1, false), (3, false)]),
        ("eis", "x", &[(1, false)]),
        ("eis", "c1", &[(2, false)]),
        ("eis", "c2", &[(3, false), (3, false)]),
        ("eis", "c3", &[(1, false)]),
        ("stimme", "a", &[(1, true), (1, true), (1, false)]),
        ("lotse", "a", &[(1, false), (1, false), (2, true), (1, true)]),
        ("lotse", "b", &[(1, false), (1, false), (1, false)]),
    ];

    #[test]
    fn every_choice_keeps_its_effects_and_conditions() {
        let mut shape = Vec::new();
        for found in MISSIONS {
            for step in found.steps {
                let choices: Vec<Shape> = step
                    .choices
                    .iter()
                    .map(|choice| (choice.effects.len(), choice.needs.is_some()))
                    .collect();
                shape.push((found.code, step.code, choices));
            }
        }
        let expected: Vec<(&str, &str, Vec<Shape>)> = SHAPE
            .iter()
            .map(|(code, step, choices)| (*code, *step, choices.to_vec()))
            .collect();
        assert_eq!(shape, expected);
    }

    #[test]
    fn every_step_has_a_free_safe_choice_and_leads_to_a_step_that_exists() {
        for mission in MISSIONS {
            assert!(mission.step(mission.start).is_some(), "{}", mission.code);
            for step in mission.steps {
                assert!(!step.choices.is_empty(), "{}:{}", mission.code, step.code);
                let safe = step.choices.iter().find(|choice| choice.safe);
                assert!(
                    safe.is_some_and(|choice| choice.needs.is_none()
                        && !choice.effects.iter().any(|effect| matches!(effect, Effect::Pay(_)))),
                    "{}:{} has no free safe choice",
                    mission.code,
                    step.code
                );
                for choice in step.choices {
                    match choice.next {
                        Next::Step(next) | Next::Wait(next, _, _) => {
                            assert!(mission.step(next).is_some(), "{}:{next}", mission.code);
                        }
                        Next::End(_) => {}
                    }
                    for effect in choice.effects {
                        match effect {
                            Effect::Wake(other) => assert!(super::mission(other).is_some()),
                            Effect::Item(code) => assert!(item(code).is_some()),
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn codes_are_unique() {
        let mut codes: Vec<&str> = MISSIONS.iter().map(|mission| mission.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), MISSIONS.len());
        assert!(mission("gibt-es-nicht").is_none());
        assert!(item("gibt-es-nicht").is_none());
    }
}
