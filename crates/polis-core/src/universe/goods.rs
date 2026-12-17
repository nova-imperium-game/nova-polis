//! The goods of the economy: the three raw resources and the goods made from
//! them in chains (study jsZ39, „Waren und Bedarf“). The chains are rules, not
//! numbers: which inputs a good needs, in which workshop it is made, on which
//! kinds of world, and which estate of the people wants it. How much a
//! workshop makes and uses is in crates/polis-config/params/ (`worlds.workshop_*`).

/// The kind of a world; some goods grow only on some kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlanetKind {
    /// A temperate world.
    Normal,
    /// An ocean world.
    Water,
    /// A jungle world.
    Jungle,
    /// A desert world.
    Arid,
    /// A gas giant.
    Gas,
}

impl PlanetKind {
    /// Every kind, in a fixed order (the generator draws from it).
    pub const ALL: &[PlanetKind] = &[
        PlanetKind::Normal,
        PlanetKind::Water,
        PlanetKind::Jungle,
        PlanetKind::Arid,
        PlanetKind::Gas,
    ];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            PlanetKind::Normal => "gemäßigt",
            PlanetKind::Water => "Wasserwelt",
            PlanetKind::Jungle => "Dschungelwelt",
            PlanetKind::Arid => "Wüstenwelt",
            PlanetKind::Gas => "Gasriese",
        }
    }
}

/// The estates of the people; each wants some goods (study jsZ39, `WST`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Estate {
    /// Settlers: work.
    Settlers,
    /// Burghers: taxes and political interest.
    Burghers,
    /// Guildsfolk: research.
    Guildsfolk,
    /// High nobility: standing with the houses.
    Nobility,
}

impl Estate {
    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Estate::Settlers => "Siedler",
            Estate::Burghers => "Bürger",
            Estate::Guildsfolk => "Zunftleute",
            Estate::Nobility => "Hochadel",
        }
    }
}

/// A good: a raw resource or something made from others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Good {
    /// Raw: hard metal.
    Adamant,
    /// Raw: crystal.
    Psikristall,
    /// Raw: fuel.
    Promethium,
    /// Food.
    Food,
    /// Steel plates.
    Steel,
    /// Lenses.
    Lenses,
    /// Fuel cells.
    Cells,
    /// Tools.
    Tools,
    /// Cogitators.
    Cogitators,
    /// Medicine.
    Medicine,
    /// Star wine.
    Wine,
    /// Relics.
    Relics,
}

impl Good {
    /// Every good, raw first, then by tier; the order in which a world
    /// makes them within a tick.
    pub const ALL: &[Good] = &[
        Good::Adamant,
        Good::Psikristall,
        Good::Promethium,
        Good::Food,
        Good::Steel,
        Good::Lenses,
        Good::Cells,
        Good::Tools,
        Good::Cogitators,
        Good::Medicine,
        Good::Wine,
        Good::Relics,
    ];

    /// The three raw resources.
    pub const RAW: &[Good] = &[Good::Adamant, Good::Psikristall, Good::Promethium];

    /// Whether the good is mined, not made.
    #[must_use]
    pub fn is_raw(self) -> bool {
        Self::RAW.contains(&self)
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Good::Adamant => "Adamant",
            Good::Psikristall => "Psikristall",
            Good::Promethium => "Promethium",
            Good::Food => "Nahrung",
            Good::Steel => "Stahlplatten",
            Good::Lenses => "Linsen",
            Good::Cells => "Treibstoffzellen",
            Good::Tools => "Werkzeug",
            Good::Cogitators => "Kogitatoren",
            Good::Medicine => "Arznei",
            Good::Wine => "Sternenwein",
            Good::Relics => "Reliquien",
        }
    }

    /// The stable code used by the server and the frontend.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Good::Adamant => "adamant",
            Good::Psikristall => "psikristall",
            Good::Promethium => "promethium",
            Good::Food => "nahrung",
            Good::Steel => "stahl",
            Good::Lenses => "linsen",
            Good::Cells => "zellen",
            Good::Tools => "werkzeug",
            Good::Cogitators => "kogitatoren",
            Good::Medicine => "arznei",
            Good::Wine => "wein",
            Good::Relics => "reliquien",
        }
    }

    /// The good with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|good| good.code() == code)
    }

    /// What one unit is made of; empty for raw goods and for food.
    #[must_use]
    pub fn inputs(self) -> &'static [Good] {
        match self {
            Good::Adamant | Good::Psikristall | Good::Promethium | Good::Food => &[],
            Good::Steel => &[Good::Adamant],
            Good::Lenses => &[Good::Psikristall],
            Good::Cells => &[Good::Promethium],
            Good::Tools => &[Good::Steel, Good::Cells],
            Good::Cogitators => &[Good::Lenses, Good::Steel],
            Good::Medicine => &[Good::Food, Good::Lenses],
            Good::Wine => &[Good::Food],
            Good::Relics => &[Good::Tools, Good::Cogitators],
        }
    }

    /// The workshop that makes the good; `None` for raw goods.
    #[must_use]
    pub fn workshop(self) -> Option<&'static str> {
        Some(match self {
            Good::Adamant | Good::Psikristall | Good::Promethium => return None,
            Good::Food => "Hydrokultur",
            Good::Steel => "Schmelze",
            Good::Lenses => "Schleiferei",
            Good::Cells => "Raffinerie",
            Good::Tools => "Manufaktur",
            Good::Cogitators => "Kogitator-Werk",
            Good::Medicine => "Apothekarium",
            Good::Wine => "Kelterei",
            Good::Relics => "Reliquienschmiede",
        })
    }

    /// The kinds of world the good can be made on; `None` means every kind.
    #[must_use]
    pub fn grows_on(self) -> Option<&'static [PlanetKind]> {
        match self {
            Good::Food => Some(&[PlanetKind::Normal, PlanetKind::Water, PlanetKind::Jungle]),
            Good::Steel => Some(&[PlanetKind::Normal, PlanetKind::Arid]),
            Good::Lenses => Some(&[PlanetKind::Normal, PlanetKind::Arid, PlanetKind::Water]),
            Good::Cells => Some(&[PlanetKind::Gas, PlanetKind::Water]),
            Good::Wine => Some(&[PlanetKind::Jungle]),
            _ => None,
        }
    }

    /// Whether a workshop for the good may stand on a world of `kind`.
    #[must_use]
    pub fn can_be_made_on(self, kind: PlanetKind) -> bool {
        !self.is_raw() && self.grows_on().is_none_or(|kinds| kinds.contains(&kind))
    }

    /// The estate of the people that wants the good, if any.
    #[must_use]
    pub fn wanted_by(self) -> Option<Estate> {
        match self {
            Good::Food => Some(Estate::Settlers),
            Good::Tools | Good::Cells => Some(Estate::Burghers),
            Good::Medicine | Good::Cogitators => Some(Estate::Guildsfolk),
            Good::Wine | Good::Relics => Some(Estate::Nobility),
            _ => None,
        }
    }

    /// The goods made from this one.
    pub fn used_for(self) -> impl Iterator<Item = Good> {
        Self::ALL
            .iter()
            .copied()
            .filter(move |good| good.inputs().contains(&self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_input_comes_earlier_in_the_order() {
        for (index, good) in Good::ALL.iter().enumerate() {
            for input in good.inputs() {
                let place = Good::ALL.iter().position(|other| other == input).unwrap();
                assert!(place < index, "{good:?} needs {input:?}, which comes later");
            }
        }
    }

    #[test]
    fn codes_are_unique_and_read_back() {
        for good in Good::ALL {
            assert_eq!(Good::from_code(good.code()), Some(*good));
        }
        assert_eq!(Good::from_code("gold"), None);
    }

    #[test]
    fn raw_goods_are_mined_not_made() {
        for good in Good::RAW {
            assert!(good.is_raw());
            assert!(good.workshop().is_none());
            assert!(!good.can_be_made_on(PlanetKind::Normal));
        }
        assert!(Good::Tools.can_be_made_on(PlanetKind::Gas), "no kind needed");
        assert!(!Good::Wine.can_be_made_on(PlanetKind::Normal));
        assert_eq!(Good::Tools.workshop(), Some("Manufaktur"));
    }

    #[test]
    fn the_chains_of_the_study() {
        assert_eq!(Good::Tools.inputs(), &[Good::Steel, Good::Cells]);
        assert_eq!(Good::Tools.wanted_by(), Some(Estate::Burghers));
        assert_eq!(Estate::Burghers.label(), "Bürger");
        let made_from_steel: Vec<Good> = Good::Steel.used_for().collect();
        assert_eq!(made_from_steel, vec![Good::Tools, Good::Cogitators]);
        assert_eq!(PlanetKind::Gas.label(), "Gasriese");
        assert_eq!(Estate::Nobility.label(), "Hochadel");
    }

    #[test]
    fn where_goods_grow_and_who_wants_them() {
        use Estate::{Burghers, Guildsfolk, Nobility, Settlers};
        use PlanetKind::{Arid, Gas, Jungle, Normal, Water};
        let kinds = |good: Good| good.grows_on().map(<[PlanetKind]>::to_vec);
        assert_eq!(kinds(Good::Food), Some(vec![Normal, Water, Jungle]));
        assert_eq!(kinds(Good::Steel), Some(vec![Normal, Arid]));
        assert_eq!(kinds(Good::Lenses), Some(vec![Normal, Arid, Water]));
        assert_eq!(kinds(Good::Cells), Some(vec![Gas, Water]));
        assert_eq!(kinds(Good::Wine), Some(vec![Jungle]));
        assert_eq!(kinds(Good::Relics), None);
        let wanted: Vec<Option<Estate>> = Good::ALL.iter().map(|good| good.wanted_by()).collect();
        assert_eq!(
            wanted,
            vec![
                None,
                None,
                None,
                Some(Settlers),
                None,
                None,
                Some(Burghers),
                Some(Burghers),
                Some(Guildsfolk),
                Some(Guildsfolk),
                Some(Nobility),
                Some(Nobility)
            ]
        );
    }
}
