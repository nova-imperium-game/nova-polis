//! The research tree: what each research needs and what it opens
//! (okf/features/research-astronomy.md). The row of a research follows from
//! what it needs, so the tree carries no numbers; cost and time come from the
//! row and `params.toml`.

use polis_config::{GameMs, Param, Settings};

use crate::universe::{PER_MILLE, Price};

/// What a research is, for the label in the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Knowledge that opens further research or a rule.
    Lore,
    /// A ship hull.
    Ship,
    /// A building.
    Building,
}

impl Kind {
    /// The label of the tree.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Kind::Lore => "Wissen",
            Kind::Ship => "Schiff",
            Kind::Building => "Gebäude",
        }
    }
}

/// A research of the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tech {
    /// The first space flight: the Schiffsschmiede and small ships.
    Communication1,
    /// Satellites: the player hears the others and can write to them.
    Communication2,
    /// The player can join a guild.
    Communication3,
    /// More energy from the Sonnenkathedralen.
    Energetics,
    /// Light lances for defence and ships.
    LanceLore,
    /// The theory of the warp.
    WarpTheory,
    /// The shield dome over a world.
    ShieldDome,
    /// The warp drive.
    WarpDrive,
    /// Ion weapons.
    IonLore,
    /// Plasma weapons.
    PlasmaLore,
    /// The cathedral ship.
    CathedralShip,
    /// The missile silo.
    MissileSilo,
    /// The scholars' network: research from anywhere (§57).
    StarNet,
    /// The Kogitator doctrine: automation of the realm (§57).
    Cogitator,
    /// The Vernichter.
    Annihilator,
    /// The siege bomber.
    SiegeBomber,
    /// The Dyson swarm around the own sun (§3, §12).
    DysonSwarm,
    /// The antidote against the astrophages (§3).
    Antidote,
}

/// What the tree knows of one research.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    /// The research.
    pub tech: Tech,
    /// The stable code of the window actions.
    pub code: &'static str,
    /// The name in the tree.
    pub name: &'static str,
    /// What it is.
    pub kind: Kind,
    /// What has to be researched first.
    pub needs: &'static [Tech],
    /// The level of Astronomie it needs, 0 for none.
    pub astronomy: AstronomyNeed,
    /// What it opens, in one sentence that names the consequence.
    pub opens: &'static str,
}

/// A research that needs a level of Astronomie: the far sight that shows
/// what is to be copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AstronomyNeed {
    /// No level.
    None,
    /// The highest level, the deep space.
    Deepest,
}

use Tech::{
    Annihilator, Antidote, CathedralShip, Cogitator, Communication1, Communication2, Communication3, DysonSwarm,
    Energetics, IonLore, LanceLore, MissileSilo, PlasmaLore, ShieldDome, SiegeBomber, StarNet, WarpDrive, WarpTheory,
};

const fn node(
    tech: Tech,
    code: &'static str,
    name: &'static str,
    kind: Kind,
    needs: &'static [Tech],
    opens: &'static str,
) -> Node {
    Node {
        tech,
        code,
        name,
        kind,
        needs,
        astronomy: AstronomyNeed::None,
        opens,
    }
}

/// The whole tree, every research needing only researches above it.
pub const TREE: &[Node] = &[
    node(
        Communication1,
        "kommunikation-1",
        "Kommunikation 1",
        Kind::Lore,
        &[],
        "Schaltet frei: die erste Raumfahrt, die Schiffsschmiede und kleine Schiffe.",
    ),
    node(
        Energetics,
        "machina-energetik",
        "Machina-Energetik",
        Kind::Lore,
        &[],
        "Bringt: mehr Energie aus jeder Sonnenkathedrale deiner Welten.",
    ),
    node(
        Communication2,
        "kommunikation-2",
        "Kommunikation 2",
        Kind::Lore,
        &[Communication1],
        "Schaltet frei: Satelliten. Du hörst die anderen und kannst ihnen schreiben.",
    ),
    node(
        LanceLore,
        "lichtlanzen",
        "Lichtlanzen-Lehre",
        Kind::Lore,
        &[Energetics],
        "Schaltet frei: Lichtlanzen für die Verteidigung und für Schiffe.",
    ),
    node(
        WarpTheory,
        "warp-theorie",
        "Warp-Theorie",
        Kind::Lore,
        &[Energetics],
        "Ermöglicht den Warp-Antrieb und das Sternennetz der Gelehrten.",
    ),
    node(
        Communication3,
        "kommunikation-3",
        "Kommunikation 3",
        Kind::Lore,
        &[Communication2],
        "Schaltet frei: Gilden. Du kannst einer Gilde beitreten.",
    ),
    node(
        ShieldDome,
        "schildkuppel",
        "Schildkuppel",
        Kind::Building,
        &[LanceLore],
        "Schaltet frei: die Schildkuppel über einer Welt mit ihrem Tor.",
    ),
    node(
        WarpDrive,
        "warp-antrieb",
        "Warp-Antrieb",
        Kind::Lore,
        &[WarpTheory],
        "Bringt: schnellere Flüge zwischen den Systemen.",
    ),
    node(
        IonLore,
        "ionen",
        "Ionen-Lehre",
        Kind::Lore,
        &[LanceLore, WarpTheory],
        "Ermöglicht Ionenwaffen, das Raketensilo und die Plasma-Lehre.",
    ),
    node(
        StarNet,
        "sternennetz",
        "Sternennetz der Gelehrten",
        Kind::Lore,
        &[Communication3, WarpTheory],
        "Bringt: Forschung von jeder Welt aus, bezahlt aus dem Reichslager.",
    ),
    node(
        PlasmaLore,
        "plasma",
        "Plasma-Lehre",
        Kind::Lore,
        &[IonLore],
        "Ermöglicht Vernichter und Belagerungsbomber.",
    ),
    node(
        CathedralShip,
        "kathedralschiff",
        "Kathedralschiff",
        Kind::Ship,
        &[IonLore, WarpDrive],
        "Schaltet frei: das Kathedralschiff, ein Großkampfschiff.",
    ),
    node(
        MissileSilo,
        "raketensilo",
        "Raketensilo",
        Kind::Building,
        &[IonLore],
        "Schaltet frei: das Raketensilo für die Verteidigung.",
    ),
    node(
        Cogitator,
        "kogitator",
        "Kogitator-Doktrin",
        Kind::Lore,
        &[StarNet],
        "Bringt: Nachschub bis zu einem Mindestbestand und Bauvorlagen für viele Welten.",
    ),
    node(
        Annihilator,
        "vernichter",
        "Vernichter",
        Kind::Ship,
        &[PlasmaLore, WarpDrive],
        "Schaltet frei: den Vernichter.",
    ),
    node(
        SiegeBomber,
        "belagerungsbomber",
        "Belagerungsbomber",
        Kind::Ship,
        &[PlasmaLore, IonLore],
        "Schaltet frei: den Belagerungsbomber für Belagerungen.",
    ),
    Node {
        tech: DysonSwarm,
        code: "dyson",
        name: "Dyson-Schwarm",
        kind: Kind::Building,
        needs: &[Energetics, WarpDrive],
        astronomy: AstronomyNeed::Deepest,
        opens: "Schaltet frei: den Dyson-Schwarm um deine eigene Sonne, ein Monument.",
    },
    node(
        Antidote,
        "gegenmittel",
        "Gegenmittel gegen Astrophagen",
        Kind::Lore,
        &[Communication2],
        "Bringt: deine Sonne erholt sich. Nur zu erforschen, wenn Astrophagen dein System befallen.",
    ),
];

impl Tech {
    /// What the tree knows of this research.
    #[must_use]
    pub fn node(self) -> &'static Node {
        TREE.iter().find(|node| node.tech == self).unwrap_or(&TREE[0])
    }

    /// The name in the tree.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.node().name
    }

    /// The row of the research in the tree: 1 for no needs, else one more
    /// than the deepest research it needs.
    #[must_use]
    pub fn rank(self) -> i64 {
        1 + self.node().needs.iter().map(|need| need.rank()).max().unwrap_or(0)
    }

    /// The stable code, as in the window actions (`kommunikation-1`).
    #[must_use]
    pub fn code(self) -> &'static str {
        self.node().code
    }

    /// The research with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        TREE.iter().find(|node| node.code == code).map(|node| node.tech)
    }

    /// What the research costs.
    #[must_use]
    pub fn price(self, settings: &Settings, moment: GameMs) -> Price {
        let value = |param| settings.value(param, moment);
        let growth = value(Param::ResearchCostGrowthPermille);
        Price {
            adamant: grown(value(Param::ResearchCostAdamant), growth, self.rank()),
            psikristall: grown(value(Param::ResearchCostPsikristall), growth, self.rank()),
        }
    }

    /// How long the research takes, in ms of game time.
    #[must_use]
    pub fn duration(self, settings: &Settings, moment: GameMs) -> i64 {
        grown(
            settings.value(Param::ResearchDurationMs, moment),
            settings.value(Param::ResearchDurationGrowthPermille, moment),
            self.rank(),
        )
    }
}

/// `base` grown by `growth` ‰ for every step after the first.
#[must_use]
pub fn grown(base: i64, growth: i64, step: i64) -> i64 {
    (1..step).fold(base, |value, _| value.saturating_mul(growth) / PER_MILLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_research_needs_only_what_stands_above_it() {
        for (index, node) in TREE.iter().enumerate() {
            for need in node.needs {
                let above = TREE[..index].iter().any(|earlier| earlier.tech == *need);
                assert!(above, "{:?} needs {need:?} below it", node.tech);
            }
        }
    }

    #[test]
    fn every_research_is_in_the_tree_once_and_its_code_reads_back() {
        let mut seen = std::collections::BTreeSet::new();
        for node in TREE {
            assert!(seen.insert(node.tech), "{:?} twice", node.tech);
            assert_eq!(Tech::from_code(node.tech.code()), Some(node.tech));
            assert_eq!(node.tech.node(), node);
        }
        assert_eq!(Tech::Communication1.code(), "kommunikation-1");
    }

    #[test]
    fn deeper_rows_cost_more_and_take_longer() {
        let settings = Settings::defaults();
        assert_eq!(Tech::Communication1.rank(), 1);
        assert_eq!(Tech::PlasmaLore.rank(), 4);
        let first = Tech::Communication1.price(&settings, GameMs(0));
        assert_eq!(
            first,
            Price {
                adamant: 1500,
                psikristall: 900
            }
        );
        let fourth = Tech::PlasmaLore.price(&settings, GameMs(0));
        assert_eq!(fourth.adamant, 1500 * 25 * 25 * 25 / 1000);
        assert!(Tech::PlasmaLore.duration(&settings, GameMs(0)) > Tech::Communication1.duration(&settings, GameMs(0)));
        assert_eq!(grown(100, 2000, 1), 100);
        assert_eq!(grown(100, 2000, 3), 400);
    }
}
