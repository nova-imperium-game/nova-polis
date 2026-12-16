//! A battle on the tile field, carried out by open rules without hidden dice
//! (§81): class against class, tactic against tactic, morale that breaks
//! under losses and under an attack from the flank, routing regiments that
//! partly return, and neighbouring armies that arrive as reinforcement. The
//! same armies, tactics and numbers always give the same result, so the
//! window before the battle can show what each tactic would bring.

use polis_config::{GameMs, Param, Settings};

use super::field::Terrain;
use super::troops::{Stats, TroopClass, scaled};
use crate::universe::PER_MILLE;

/// The tactic of a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tactic {
    /// Everything advances at once; close combat from the first round.
    Assault,
    /// The line binds, the riders go round and fall into the back.
    Flank,
    /// The line stands: more protection and morale.
    Hold,
    /// Marksmen and batteries fire, the line only screens them.
    Range,
}

impl Tactic {
    /// Every tactic.
    pub const ALL: &[Tactic] = &[Tactic::Assault, Tactic::Flank, Tactic::Hold, Tactic::Range];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Tactic::Assault => "Sturmangriff",
            Tactic::Flank => "Flankieren",
            Tactic::Hold => "Defensiv halten",
            Tactic::Range => "Auf Reichweite",
        }
    }

    /// The code of the windows.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Tactic::Assault => "sturm",
            Tactic::Flank => "flank",
            Tactic::Hold => "defensiv",
            Tactic::Range => "reichw",
        }
    }

    /// The tactic with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|tactic| tactic.code() == code)
    }

    /// What it does, in German.
    #[must_use]
    pub fn effect(self) -> &'static str {
        match self {
            Tactic::Assault => {
                "Alles rückt sofort vor, Nahkampf stärker. Schlägt „Auf Reichweite“, verliert gegen „Defensiv halten“."
            }
            Tactic::Flank => {
                "Reiter gehen außen herum: der Gegner verliert jede Runde Moral, wenn er keine Reiter hat. Schlägt „Auf Reichweite“."
            }
            Tactic::Hold => {
                "Die Linie steht: Schutz und Moral höher. Schlägt „Sturmangriff“, verliert gegen „Auf Reichweite“."
            }
            Tactic::Range => {
                "Schützen und Geschütze feuern stärker. Schlägt „Defensiv halten“, verliert gegen „Sturmangriff“ und „Flankieren“."
            }
        }
    }

    fn beats(self, other: Tactic) -> bool {
        matches!(
            (self, other),
            (Tactic::Assault | Tactic::Flank, Tactic::Range)
                | (Tactic::Hold, Tactic::Assault)
                | (Tactic::Range, Tactic::Hold)
        )
    }

    /// +1 when this tactic beats `other`, −1 when it loses onto it, else 0.
    #[must_use]
    pub fn edge(self, other: Tactic) -> i64 {
        i64::from(self.beats(other)) - i64::from(other.beats(self))
    }
}

/// What a side spends command points on before the battle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Support {
    /// The strongest regiment of the enemy is hit before the battle.
    Orbital,
    /// A wall of smoke: fire hits the own side less.
    Smoke,
}

impl Support {
    /// Every support.
    pub const ALL: &[Support] = &[Support::Orbital, Support::Smoke];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Support::Orbital => "Orbitalschlag",
            Support::Smoke => "Rauchwand",
        }
    }

    /// The code of the windows.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Support::Orbital => "orbital",
            Support::Smoke => "rauch",
        }
    }

    /// The support with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|support| support.code() == code)
    }

    /// The command points it costs.
    #[must_use]
    pub fn points(self, settings: &Settings, moment: GameMs) -> i64 {
        settings.value(
            match self {
                Support::Orbital => Param::GroundOrbitalPoints,
                Support::Smoke => Param::GroundSmokePoints,
            },
            moment,
        )
    }
}

/// A regiment as it enters the battle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    /// Its values.
    pub stats: Stats,
    /// Its soldiers kept.
    pub soldiers: i64,
    /// Whether it belongs onto a neighbouring army that arrives later.
    pub late: bool,
}

/// One side of a battle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    /// The regiments.
    pub units: Vec<Unit>,
    /// The tactic.
    pub tactic: Tactic,
    /// Whether the army came by forced march this turn.
    pub forced: bool,
    /// Whether it is entrenched (counts for the defender only).
    pub entrenched: bool,
    /// What it spends command points on.
    pub support: Option<Support>,
}

/// The result of a battle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Whether the attacker won.
    pub attacker_won: bool,
    /// The rounds fought.
    pub rounds: i64,
    /// The soldiers of each regiment of the attacker after the battle.
    pub attacker_men: Vec<i64>,
    /// The soldiers of each regiment of the defender after the battle.
    pub defender_men: Vec<i64>,
}

#[derive(Clone, Copy, Debug)]
struct Fighter {
    unit: Unit,
    hits: i64,
    start: i64,
    morale: i64,
    routed: bool,
    fought: bool,
}

impl Fighter {
    fn soldiers(&self) -> i64 {
        let tough = self.unit.stats.toughness.max(1);
        (self.hits + tough - 1) / tough
    }

    fn active(&self, round: i64, reinforce: i64) -> bool {
        self.hits > 0 && !self.routed && (!self.unit.late || round >= reinforce)
    }

    fn standing(&self) -> bool {
        self.hits > 0 && !self.routed
    }
}

/// The numbers of a battle, read once.
struct Rules {
    melee_round: i64,
    reinforce_round: i64,
    rounds: i64,
    edge: i64,
    edge_morale: i64,
    assault: i64,
    hold_defence: i64,
    hold_morale: i64,
    range_fire: i64,
    flank_morale: i64,
    counter: i64,
    forced_attack: i64,
    forced_morale: i64,
    entrench: i64,
    height_fire: i64,
    ruins_cover: i64,
    suburb: i64,
    fortress: i64,
    morale_per_loss: i64,
    rout_return: i64,
    mitigation_max: i64,
    orbital: i64,
    smoke: i64,
}

impl Rules {
    fn read(settings: &Settings, moment: GameMs) -> Self {
        let value = |param| settings.value(param, moment);
        Self {
            melee_round: value(Param::GroundMeleeRound),
            reinforce_round: value(Param::GroundReinforceRound),
            rounds: value(Param::GroundBattleRounds),
            edge: value(Param::GroundTacticEdgePermille),
            edge_morale: value(Param::GroundTacticEdgeMorale),
            assault: value(Param::GroundAssaultMeleePermille),
            hold_defence: value(Param::GroundHoldDefencePermille),
            hold_morale: value(Param::GroundHoldMorale),
            range_fire: value(Param::GroundRangeFirePermille),
            flank_morale: value(Param::GroundFlankMorale),
            counter: value(Param::GroundCounterPermille),
            forced_attack: value(Param::GroundForcedAttackPermille),
            forced_morale: value(Param::GroundForcedMorale),
            entrench: value(Param::GroundEntrenchDefencePermille),
            height_fire: value(Param::GroundHeightFirePermille),
            ruins_cover: value(Param::GroundRuinsCoverPermille),
            suburb: value(Param::GroundSuburbDefencePermille),
            fortress: value(Param::GroundFortressDefencePermille),
            morale_per_loss: value(Param::GroundMoralePerLoss),
            rout_return: value(Param::GroundRoutReturnPermille),
            mitigation_max: value(Param::GroundMitigationMaxPermille),
            orbital: value(Param::GroundOrbitalPermille),
            smoke: value(Param::GroundSmokePermille),
        }
    }
}

/// Which of the two sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Attacker,
    Defender,
}

/// The number of sides of a battle.
const SIDES: usize = Role::Defender as usize + 1;

struct Battle<'setup> {
    rules: Rules,
    terrain: Terrain,
    sides: [&'setup Side; SIDES],
    fighters: [Vec<Fighter>; SIDES],
}

impl<'setup> Battle<'setup> {
    /// The battle at its start: the fighters with their hits and morale.
    fn new(rules: Rules, terrain: Terrain, sides: [&'setup Side; SIDES]) -> Self {
        let fighters = [0, 1].map(|index| {
            let side = sides[index];
            let edge = side.tactic.edge(sides[1 - index].tactic) * rules.edge_morale;
            let hold = if side.tactic == Tactic::Hold {
                rules.hold_morale
            } else {
                0
            };
            let forced = if side.forced { rules.forced_morale } else { 0 };
            side.units
                .iter()
                .map(|unit| {
                    let hits = unit.soldiers.saturating_mul(unit.stats.toughness);
                    Fighter {
                        unit: *unit,
                        hits,
                        start: hits,
                        morale: unit.stats.morale + edge + hold - forced,
                        routed: false,
                        fought: false,
                    }
                })
                .collect::<Vec<_>>()
        });
        Battle {
            rules,
            terrain,
            sides,
            fighters,
        }
    }
}

impl Battle<'_> {
    fn role(index: usize) -> Role {
        if index == 0 { Role::Attacker } else { Role::Defender }
    }

    fn active(&self, index: usize, round: i64) -> Vec<usize> {
        self.fighters[index]
            .iter()
            .enumerate()
            .filter(|(_, fighter)| fighter.active(round, self.rules.reinforce_round))
            .map(|(position, _)| position)
            .collect()
    }

    /// The bonus in ‰ on the damage a fighter of side `index` deals.
    fn attack_bonus(&self, index: usize, fighter: &Fighter) -> i64 {
        let side = self.sides[index];
        let class = fighter.unit.stats.class;
        let mut bonus = side.tactic.edge(self.sides[1 - index].tactic) * self.rules.edge;
        if !fighter.fought {
            bonus += fighter.unit.stats.first_strike;
        }
        if side.tactic == Tactic::Assault && !class.ranged() {
            bonus += self.rules.assault;
        }
        if side.tactic == Tactic::Range && class.ranged() {
            bonus += self.rules.range_fire;
        }
        if side.forced {
            bonus -= self.rules.forced_attack;
        }
        if Self::role(index) == Role::Defender && class.ranged() && self.terrain == Terrain::Height {
            bonus += self.rules.height_fire;
        }
        bonus
    }

    /// The protection in ‰ of a fighter of side `index`.
    fn protection(&self, index: usize, fighter: &Fighter) -> i64 {
        let side = self.sides[index];
        let mut bonus = 0;
        if side.tactic == Tactic::Hold {
            bonus += self.rules.hold_defence;
        }
        if Self::role(index) == Role::Defender {
            if side.entrenched {
                bonus += self.rules.entrench;
            }
            bonus += match self.terrain {
                Terrain::Suburb => self.rules.suburb,
                Terrain::Fortress => self.rules.fortress,
                _ => 0,
            };
        }
        scaled(fighter.unit.stats.defence, bonus).min(self.rules.mitigation_max)
    }

    /// The cover in ‰ of a fighter of side `index` against fire.
    fn cover(&self, index: usize, fighter: &Fighter) -> i64 {
        let side = self.sides[index];
        let mut cover = fighter.unit.stats.cover;
        if side.support == Some(Support::Smoke) {
            cover += self.rules.smoke;
        }
        if Self::role(index) == Role::Defender && self.terrain == Terrain::Ruins {
            cover += self.rules.ruins_cover;
        }
        cover.min(PER_MILLE)
    }

    fn fights(&self, index: usize, class: TroopClass, round: i64) -> bool {
        let tactic = self.sides[index].tactic;
        class.ranged()
            || round >= self.rules.melee_round
            || tactic == Tactic::Assault
            || (tactic == Tactic::Flank && class == TroopClass::Riders)
    }

    /// The damage side `index` deals in `round` onto each fighter of the other side.
    fn volley(&self, index: usize, round: i64) -> Vec<i64> {
        let enemy = 1 - index;
        let targets = self.active(enemy, round);
        let mut damage = vec![0; self.fighters[enemy].len()];
        let total: i64 = targets.iter().map(|target| self.fighters[enemy][*target].hits).sum();
        if total <= 0 {
            return damage;
        }
        for shooter in self.active(index, round) {
            let fighter = &self.fighters[index][shooter];
            let class = fighter.unit.stats.class;
            if !self.fights(index, class, round) {
                continue;
            }
            let base = fighter.soldiers().saturating_mul(fighter.unit.stats.attack) / PER_MILLE;
            let dealt = scaled(base, self.attack_bonus(index, fighter));
            for target in &targets {
                let victim = &self.fighters[enemy][*target];
                let mut part = dealt.saturating_mul(victim.hits) / total;
                if class.beats().contains(&victim.unit.stats.class) {
                    part = scaled(part, self.rules.counter);
                }
                part = scaled(part, -self.protection(enemy, victim));
                if class.ranged() {
                    part = scaled(part, -self.cover(enemy, victim));
                }
                damage[*target] += part.max(0);
            }
        }
        damage
    }

    fn orbital_strike(&mut self) {
        for index in [0, 1] {
            if self.sides[index].support != Some(Support::Orbital) {
                continue;
            }
            let enemy = 1 - index;
            let strongest = self.fighters[enemy]
                .iter()
                .enumerate()
                .filter(|(_, fighter)| !fighter.unit.late)
                .max_by_key(|(position, fighter)| (fighter.hits, usize::MAX - position))
                .map(|(position, _)| position);
            if let Some(position) = strongest {
                let victim = &mut self.fighters[enemy][position];
                victim.hits = scaled(victim.hits, -self.rules.orbital).max(0);
            }
        }
    }

    fn round(&mut self, round: i64) {
        let damage = [self.volley(0, round), self.volley(1, round)];
        for index in [0, 1] {
            let fighting: Vec<usize> = self.active(index, round);
            for position in &fighting {
                let class = self.fighters[index][*position].unit.stats.class;
                let fights = self.fights(index, class, round);
                let fighter = &mut self.fighters[index][*position];
                fighter.fought |= fights;
            }
            let enemy = 1 - index;
            let flanked = self.sides[enemy].tactic == Tactic::Flank
                && round >= self.rules.melee_round
                && !fighting
                    .iter()
                    .any(|position| self.fighters[index][*position].unit.stats.class == TroopClass::Riders);
            for position in fighting {
                let lost = damage[enemy][position];
                let fighter = &mut self.fighters[index][position];
                let share = lost.min(fighter.hits).saturating_mul(PER_MILLE) / fighter.start.max(1);
                fighter.hits = (fighter.hits - lost).max(0);
                fighter.morale -= share.saturating_mul(self.rules.morale_per_loss) / PER_MILLE;
                if flanked {
                    fighter.morale -= self.rules.flank_morale;
                }
                if fighter.morale <= 0 {
                    fighter.routed = true;
                }
            }
        }
    }

    fn standing(&self, index: usize) -> i64 {
        self.fighters[index]
            .iter()
            .filter(|fighter| fighter.standing())
            .map(|fighter| fighter.hits.saturating_mul(PER_MILLE) / fighter.start.max(1))
            .sum()
    }

    fn men_after(&self, index: usize) -> Vec<i64> {
        self.fighters[index]
            .iter()
            .map(|fighter| {
                let soldiers = fighter.soldiers();
                let kept = if fighter.routed {
                    soldiers.saturating_mul(self.rules.rout_return) / PER_MILLE
                } else {
                    soldiers
                };
                let lost = (fighter.unit.soldiers - kept).max(0);
                (kept + lost.saturating_mul(fighter.unit.stats.heal) / PER_MILLE).min(fighter.unit.soldiers)
            })
            .collect()
    }
}

/// Carries out a battle of `attacker` against `defender` on `terrain`.
#[must_use]
pub fn fight(settings: &Settings, moment: GameMs, terrain: Terrain, attacker: &Side, defender: &Side) -> Outcome {
    let mut battle = Battle::new(Rules::read(settings, moment), terrain, [attacker, defender]);
    battle.orbital_strike();
    let mut rounds = 0;
    while rounds < battle.rules.rounds {
        let next = rounds + 1;
        if battle.active(0, next).is_empty() || battle.active(1, next).is_empty() {
            let waiting = |index: usize| battle.fighters[index].iter().any(Fighter::standing);
            if !(waiting(0) && waiting(1)) || next >= battle.rules.reinforce_round {
                break;
            }
        }
        battle.round(next);
        rounds = next;
    }
    let attacker_won = battle.standing(0) > battle.standing(1);
    Outcome {
        attacker_won,
        rounds,
        attacker_men: battle.men_after(0),
        defender_men: battle.men_after(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground::troops::{Armour, Design, Gear, Weapon};

    fn stats(class: TroopClass) -> Stats {
        Design {
            owner: None,
            name: String::new(),
            class,
            weapon: Weapon::Standard,
            armour: Armour::Standard,
            gear: Gear::Banner,
        }
        .stats(&Settings::defaults(), GameMs(0))
    }

    fn unit(class: TroopClass) -> Unit {
        let stats = stats(class);
        Unit {
            stats,
            soldiers: stats.soldiers,
            late: false,
        }
    }

    fn side(units: Vec<Unit>, tactic: Tactic) -> Side {
        Side {
            units,
            tactic,
            forced: false,
            entrenched: false,
            support: None,
        }
    }

    fn line() -> Vec<Unit> {
        vec![
            unit(TroopClass::Infantry),
            unit(TroopClass::Infantry),
            unit(TroopClass::Marksmen),
            unit(TroopClass::Walker),
        ]
    }

    fn battle(attacker: &Side, defender: &Side, terrain: Terrain) -> Outcome {
        fight(&Settings::defaults(), GameMs(0), terrain, attacker, defender)
    }

    #[test]
    fn the_tactics_beat_each_other_in_a_ring() {
        use Tactic::{Assault, Flank, Hold, Range};
        assert_eq!(Assault.edge(Range), 1);
        assert_eq!(Assault.edge(Hold), -1);
        assert_eq!(Flank.edge(Range), 1);
        assert_eq!(Flank.edge(Hold), 0);
        assert_eq!(Hold.edge(Assault), 1);
        assert_eq!(Hold.edge(Range), -1);
        assert_eq!(Range.edge(Hold), 1);
        assert_eq!(Range.edge(Assault), -1);
        assert_eq!(Range.edge(Flank), -1);
        assert_eq!(Assault.edge(Assault), 0);
        assert_eq!(Assault.edge(Flank), 0);
        for tactic in Tactic::ALL {
            assert_eq!(Tactic::from_code(tactic.code()), Some(*tactic));
            assert!(tactic.effect().contains('„') && !tactic.label().is_empty());
        }
        assert_eq!(Tactic::from_code("x"), None);
        for support in Support::ALL {
            assert_eq!(Support::from_code(support.code()), Some(*support));
            assert_ne!(support.label(), "");
        }
        assert_eq!(Support::from_code("x"), None);
        let settings = Settings::defaults();
        assert_eq!(Support::Orbital.points(&settings, GameMs(0)), 2);
        assert_eq!(Support::Smoke.points(&settings, GameMs(0)), 1);
    }

    #[test]
    fn the_same_battle_ends_the_same() {
        let attacker = side(line(), Tactic::Assault);
        let defender = side(line(), Tactic::Hold);
        let first = battle(&attacker, &defender, Terrain::Plain);
        assert_eq!(first, battle(&attacker, &defender, Terrain::Plain));
        assert!(!first.attacker_won, "an assault runs into a line that holds");
        assert!(first.rounds >= 1);
        assert_eq!(first.attacker_men.len(), 4);
        assert_eq!(first.defender_men.len(), 4);
    }

    #[test]
    fn a_mirror_battle_goes_to_the_defender() {
        let attacker = side(line(), Tactic::Flank);
        let defender = side(line(), Tactic::Flank);
        let outcome = battle(&attacker, &defender, Terrain::Plain);
        assert!(!outcome.attacker_won, "a tie keeps the defender on the field");
        assert_eq!(outcome.attacker_men, outcome.defender_men);
    }

    #[test]
    fn more_troops_win() {
        let mut big = line();
        big.extend(line());
        let outcome = battle(&side(big, Tactic::Flank), &side(line(), Tactic::Flank), Terrain::Plain);
        assert!(outcome.attacker_won);
        let lost: i64 = outcome.defender_men.iter().sum();
        let kept: i64 = outcome.attacker_men.iter().sum();
        assert!(kept > lost, "{kept} > {lost}");
    }

    #[test]
    fn the_better_tactic_turns_an_even_battle() {
        let even = battle(
            &side(line(), Tactic::Range),
            &side(line(), Tactic::Hold),
            Terrain::Plain,
        );
        assert!(even.attacker_won, "fire breaks a line that only stands");
        let worse = battle(
            &side(line(), Tactic::Hold),
            &side(line(), Tactic::Range),
            Terrain::Plain,
        );
        assert!(!worse.attacker_won);
    }

    #[test]
    fn the_fortress_protects_the_defender() {
        let mut big = line();
        big.push(unit(TroopClass::Infantry));
        let open = battle(
            &side(big.clone(), Tactic::Flank),
            &side(line(), Tactic::Flank),
            Terrain::Plain,
        );
        assert!(open.attacker_won);
        let walls = battle(
            &side(big, Tactic::Flank),
            &side(line(), Tactic::Flank),
            Terrain::Fortress,
        );
        assert!(!walls.attacker_won, "the walls make up for a regiment");
    }

    #[test]
    fn nothing_against_nothing_is_no_battle() {
        let outcome = battle(
            &side(Vec::new(), Tactic::Hold),
            &side(line(), Tactic::Hold),
            Terrain::Plain,
        );
        assert!(!outcome.attacker_won);
        assert_eq!(outcome.rounds, 0);
        let empty = battle(
            &side(line(), Tactic::Hold),
            &side(Vec::new(), Tactic::Hold),
            Terrain::Plain,
        );
        assert!(empty.attacker_won, "an empty field is taken");
        assert_eq!(empty.rounds, 0);
        assert_eq!(empty.attacker_men, vec![120, 120, 90, 10]);
    }

    fn custom(class: TroopClass, weapon: Weapon, gear: Gear) -> Unit {
        let stats = Design {
            owner: None,
            name: String::new(),
            class,
            weapon,
            armour: Armour::Standard,
            gear,
        }
        .stats(&Settings::defaults(), GameMs(0));
        Unit {
            stats,
            soldiers: stats.soldiers,
            late: false,
        }
    }

    fn late(mut unit: Unit) -> Unit {
        unit.late = true;
        unit
    }

    fn fresh<'setup>(attacker: &'setup Side, defender: &'setup Side, terrain: Terrain) -> Battle<'setup> {
        Battle::new(
            Rules::read(&Settings::defaults(), GameMs(0)),
            terrain,
            [attacker, defender],
        )
    }

    #[test]
    fn tactics_and_support_read_in_german() {
        let tactics: Vec<&str> = Tactic::ALL.iter().map(|tactic| tactic.label()).collect();
        assert_eq!(
            tactics,
            ["Sturmangriff", "Flankieren", "Defensiv halten", "Auf Reichweite"]
        );
        let supports: Vec<&str> = Support::ALL.iter().map(|support| support.label()).collect();
        assert_eq!(supports, ["Orbitalschlag", "Rauchwand"]);
    }

    #[test]
    fn a_fighter_counts_soldiers_by_toughness_and_stands_while_it_has_hits() {
        let mut fighter = Fighter {
            unit: unit(TroopClass::Battery),
            hits: 24,
            start: 36,
            morale: 1,
            routed: false,
            fought: false,
        };
        assert_eq!(fighter.soldiers(), 4);
        fighter.hits = 25;
        assert_eq!(fighter.soldiers(), 5);
        assert!(fighter.active(1, 2) && fighter.standing());
        fighter.unit.late = true;
        assert!(!fighter.active(1, 2), "the neighbours come later");
        assert!(fighter.active(2, 2));
        fighter.hits = 0;
        assert!(!fighter.active(2, 2) && !fighter.standing());
        fighter.hits = 1;
        fighter.routed = true;
        assert!(!fighter.active(2, 2) && !fighter.standing());
    }

    #[test]
    fn the_attack_bonus_adds_tactic_class_march_and_height() {
        use Tactic::{Assault, Flank, Hold, Range};
        let bonus =
            |tactics: (Tactic, Tactic), unit: Unit, index: usize, terrain: Terrain, forced: bool, fought: bool| {
                let mut attacker = side(vec![unit], tactics.0);
                attacker.forced = forced;
                let defender = side(vec![unit], tactics.1);
                let battle = fresh(&attacker, &defender, terrain);
                let mut fighter = battle.fighters[index][0];
                fighter.fought = fought;
                battle.attack_bonus(index, &fighter)
            };
        let infantry = unit(TroopClass::Infantry);
        let marksmen = unit(TroopClass::Marksmen);
        let precise = custom(TroopClass::Infantry, Weapon::Precise, Gear::Banner);
        assert_eq!(bonus((Assault, Range), infantry, 0, Terrain::Plain, false, true), 350);
        assert_eq!(bonus((Assault, Range), precise, 0, Terrain::Plain, false, false), 600);
        assert_eq!(bonus((Flank, Flank), precise, 0, Terrain::Plain, false, false), 250);
        assert_eq!(bonus((Flank, Flank), precise, 0, Terrain::Plain, false, true), 0);
        assert_eq!(bonus((Assault, Hold), marksmen, 0, Terrain::Plain, false, true), -200);
        assert_eq!(bonus((Flank, Flank), infantry, 0, Terrain::Plain, false, true), 0);
        assert_eq!(bonus((Range, Hold), marksmen, 0, Terrain::Plain, false, true), 400);
        assert_eq!(bonus((Range, Hold), infantry, 0, Terrain::Plain, false, true), 200);
        assert_eq!(bonus((Flank, Flank), infantry, 0, Terrain::Plain, true, true), -150);
        assert_eq!(bonus((Flank, Hold), marksmen, 1, Terrain::Height, false, true), 250);
        assert_eq!(bonus((Flank, Hold), infantry, 1, Terrain::Height, false, true), 0);
        assert_eq!(bonus((Flank, Hold), marksmen, 0, Terrain::Height, false, true), 0);
        assert_eq!(bonus((Flank, Hold), marksmen, 1, Terrain::Plain, false, true), 0);
    }

    #[test]
    fn protection_adds_hold_trenches_and_walls_up_to_a_cap() {
        use TroopClass::{Infantry, Walker};
        let guard = |class: TroopClass, tactic: Tactic, index: usize, terrain: Terrain, entrenched: bool| {
            let mut attacker = side(vec![unit(class)], tactic);
            attacker.entrenched = entrenched;
            let mut defender = side(vec![unit(class)], tactic);
            defender.entrenched = entrenched;
            let battle = fresh(&attacker, &defender, terrain);
            battle.protection(index, &battle.fighters[index][0])
        };
        assert_eq!(guard(Infantry, Tactic::Hold, 0, Terrain::Plain, false), 375);
        assert_eq!(
            guard(Infantry, Tactic::Flank, 0, Terrain::Suburb, true),
            300,
            "no walls for the attacker"
        );
        assert_eq!(guard(Infantry, Tactic::Flank, 1, Terrain::Plain, false), 300);
        assert_eq!(guard(Infantry, Tactic::Flank, 1, Terrain::Plain, true), 360);
        assert_eq!(guard(Infantry, Tactic::Flank, 1, Terrain::Suburb, false), 345);
        assert_eq!(guard(Infantry, Tactic::Flank, 1, Terrain::Fortress, false), 480);
        assert_eq!(guard(Walker, Tactic::Hold, 1, Terrain::Fortress, true), 800);
    }

    #[test]
    fn cover_comes_from_gear_smoke_and_ruins() {
        let smoke = custom(TroopClass::Marksmen, Weapon::Standard, Gear::Smoke);
        let plain = unit(TroopClass::Marksmen);
        let cover = |chosen: Unit, index: usize, terrain: Terrain, support: Option<Support>| {
            let mut attacker = side(vec![chosen], Tactic::Flank);
            attacker.support = support;
            let mut defender = side(vec![chosen], Tactic::Flank);
            defender.support = support;
            let battle = fresh(&attacker, &defender, terrain);
            battle.cover(index, &battle.fighters[index][0])
        };
        assert_eq!(cover(smoke, 0, Terrain::Plain, None), 250);
        assert_eq!(cover(smoke, 0, Terrain::Plain, Some(Support::Smoke)), 500);
        assert_eq!(cover(smoke, 0, Terrain::Plain, Some(Support::Orbital)), 250);
        assert_eq!(cover(plain, 1, Terrain::Ruins, None), 300);
        assert_eq!(cover(plain, 0, Terrain::Ruins, None), 0);
        assert_eq!(cover(smoke, 1, Terrain::Ruins, Some(Support::Smoke)), 800);
    }

    #[test]
    fn who_fights_in_which_round() {
        use TroopClass::{Infantry, Marksmen, Riders};
        let fights = |tactic: Tactic, class: TroopClass, round: i64| {
            let attacker = side(vec![unit(class)], tactic);
            let defender = side(vec![unit(class)], Tactic::Hold);
            fresh(&attacker, &defender, Terrain::Plain).fights(0, class, round)
        };
        assert!(fights(Tactic::Hold, Marksmen, 1), "fire from the first round");
        assert!(!fights(Tactic::Hold, Infantry, 1));
        assert!(fights(Tactic::Hold, Infantry, 2), "melee from round two");
        assert!(fights(Tactic::Assault, Infantry, 1));
        assert!(fights(Tactic::Flank, Riders, 1));
        assert!(!fights(Tactic::Flank, Infantry, 1));
        assert!(!fights(Tactic::Hold, Riders, 1));
    }

    #[test]
    fn a_volley_follows_attack_counters_protection_and_cover() {
        use TroopClass::{Infantry, Marksmen};
        let volley = |shooter: TroopClass, target: TroopClass, round: i64| {
            let attacker = side(vec![unit(shooter)], Tactic::Flank);
            let defender = side(vec![unit(target)], Tactic::Flank);
            fresh(&attacker, &defender, Terrain::Plain).volley(0, round)
        };
        assert_eq!(volley(Infantry, Infantry, 2), [25]);
        assert_eq!(volley(Infantry, Marksmen, 2), [39]);
        assert_eq!(volley(Marksmen, Infantry, 1), [21]);
        assert_eq!(volley(Infantry, Infantry, 1), [0], "no melee in the first round");
        let attacker = side(vec![unit(Marksmen)], Tactic::Flank);
        let defender = side(vec![custom(Infantry, Weapon::Standard, Gear::Smoke)], Tactic::Flank);
        assert_eq!(
            fresh(&attacker, &defender, Terrain::Plain).volley(0, 1),
            [15],
            "smoke covers against fire"
        );
    }

    #[test]
    fn the_orbital_strike_hits_the_strongest_who_stands_from_the_start() {
        let mut reserve = late(unit(TroopClass::Walker));
        reserve.soldiers = 20;
        let line = vec![unit(TroopClass::Infantry), unit(TroopClass::Walker), reserve];
        let mut attacker = side(line.clone(), Tactic::Flank);
        attacker.support = Some(Support::Orbital);
        let defender = side(line.clone(), Tactic::Flank);
        let mut battle = fresh(&attacker, &defender, Terrain::Plain);
        battle.orbital_strike();
        let hits = |battle: &Battle<'_>, index: usize| -> Vec<i64> {
            battle.fighters[index].iter().map(|fighter| fighter.hits).collect()
        };
        assert_eq!(hits(&battle, 1), [120, 91, 280]);
        assert_eq!(hits(&battle, 0), [120, 140, 280]);
        let quiet = side(line.clone(), Tactic::Flank);
        let mut answer = side(line, Tactic::Flank);
        answer.support = Some(Support::Orbital);
        let mut battle = fresh(&quiet, &answer, Terrain::Plain);
        battle.orbital_strike();
        assert_eq!(hits(&battle, 0), [120, 91, 280]);
        assert_eq!(hits(&battle, 1), [120, 140, 280]);
    }

    #[test]
    fn a_round_marks_who_fought_and_a_flank_hurts_without_riders() {
        let morale = |tactic: Tactic, defenders: Vec<Unit>, round: i64| {
            let attacker = side(vec![unit(TroopClass::Infantry)], tactic);
            let defender = side(defenders, Tactic::Hold);
            let mut battle = fresh(&attacker, &defender, Terrain::Plain);
            let damage = battle.volley(0, round);
            let before = battle.fighters[1][0];
            battle.round(round);
            let share = damage[0].min(before.hits) * PER_MILLE / before.start;
            (before.morale - share * 150 / PER_MILLE) - battle.fighters[1][0].morale
        };
        let infantry = unit(TroopClass::Infantry);
        let riders = unit(TroopClass::Riders);
        assert_eq!(morale(Tactic::Flank, vec![infantry], 2), 15);
        assert_eq!(morale(Tactic::Flank, vec![infantry], 1), 0);
        assert_eq!(morale(Tactic::Flank, vec![infantry, riders], 2), 0);
        assert_eq!(morale(Tactic::Flank, vec![infantry, late(riders)], 2), 0);
        assert_eq!(morale(Tactic::Hold, vec![infantry], 2), 0);
        let attacker = side(vec![unit(TroopClass::Marksmen), infantry], Tactic::Hold);
        let defender = side(vec![infantry], Tactic::Hold);
        let mut battle = fresh(&attacker, &defender, Terrain::Plain);
        battle.round(1);
        let fought: Vec<bool> = battle.fighters[0].iter().map(|fighter| fighter.fought).collect();
        assert_eq!(fought, [true, false]);
        battle.round(2);
        assert!(battle.fighters[0][1].fought, "once fought stays fought");
    }

    #[test]
    fn what_stands_and_what_comes_back() {
        let medic = custom(TroopClass::Infantry, Weapon::Standard, Gear::Medic);
        let attacker = side(vec![medic, medic, medic, medic], Tactic::Hold);
        let defender = side(vec![medic], Tactic::Hold);
        let mut battle = fresh(&attacker, &defender, Terrain::Plain);
        battle.fighters[0][0].hits = 60;
        battle.fighters[0][1].hits = 60;
        battle.fighters[0][1].routed = true;
        battle.fighters[0][3].hits = 0;
        assert_eq!(battle.standing(0), 500 + 1000);
        assert_eq!(battle.men_after(0), [75, 52, 120, 30]);
    }

    #[test]
    fn the_tactics_set_the_morale_at_the_start() {
        let base = unit(TroopClass::Infantry).stats.morale;
        let start = |attacker: Tactic, defender: Tactic, forced: bool| {
            let mut first = side(vec![unit(TroopClass::Infantry)], attacker);
            first.forced = forced;
            let second = side(vec![unit(TroopClass::Infantry)], defender);
            let battle = fresh(&first, &second, Terrain::Plain);
            (battle.fighters[0][0].morale - base, battle.fighters[1][0].morale - base)
        };
        assert_eq!(start(Tactic::Assault, Tactic::Range, false), (10, -10));
        assert_eq!(start(Tactic::Flank, Tactic::Hold, false), (0, 10));
        assert_eq!(start(Tactic::Flank, Tactic::Flank, true), (-10, 0));
    }

    #[test]
    fn a_long_battle_lasts_all_rounds_and_late_neighbours_are_waited_for() {
        let walls = vec![unit(TroopClass::Walker)];
        let long = battle(
            &side(walls.clone(), Tactic::Hold),
            &side(walls, Tactic::Hold),
            Terrain::Fortress,
        );
        assert_eq!(long.rounds, 8);
        let waiting = battle(
            &side(vec![late(unit(TroopClass::Infantry))], Tactic::Hold),
            &side(vec![unit(TroopClass::Marksmen)], Tactic::Hold),
            Terrain::Plain,
        );
        assert!(waiting.rounds >= 2, "{waiting:?}");
    }
}
