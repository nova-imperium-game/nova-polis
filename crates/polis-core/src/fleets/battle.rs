//! One round of a battle (ideas sections 9, 14 and 17): both sides fire at
//! once; the shields of a group take the first hits of the round, then the
//! structure; damage that does not destroy a ship stays on its group as wear.
//! The target priority of a side sends its fire to one class first, with a
//! bonus when that class is on the field.

use std::collections::BTreeMap;

use crate::universe::PER_MILLE;

/// The class of a target, for the priority of the fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Class {
    /// Interceptors, frigates and hunters.
    Small,
    /// Capital ships.
    Large,
    /// The lances of a defence ring.
    Tower,
}

/// What a side fires at first („Zielvorrang“).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Focus {
    /// „Jäger zuerst“.
    #[default]
    Small,
    /// „Großkampfschiffe zuerst“.
    Large,
    /// „Türme zuerst“.
    Towers,
}

impl Focus {
    /// Every priority.
    pub const ALL: &[Focus] = &[Focus::Small, Focus::Large, Focus::Towers];

    /// The class it favours.
    #[must_use]
    pub fn class(self) -> Class {
        match self {
            Focus::Small => Class::Small,
            Focus::Large => Class::Large,
            Focus::Towers => Class::Tower,
        }
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Focus::Small => "Jäger zuerst",
            Focus::Large => "Großkampfschiffe zuerst",
            Focus::Towers => "Türme zuerst",
        }
    }

    /// What it does.
    #[must_use]
    pub fn meaning(self) -> &'static str {
        match self {
            Focus::Small => "nimmt dem Gegner die Abfangjäger",
            Focus::Large => "Feuer auf die Großkampfschiffe",
            Focus::Towers => "bricht den Verteidigungsring",
        }
    }

    /// The code used in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Focus::Small => "jaeger",
            Focus::Large => "gross",
            Focus::Towers => "turm",
        }
    }

    /// The priority of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Focus::ALL.iter().copied().find(|focus| focus.code() == code)
    }
}

/// A group of equal targets on the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// A key that stays the same between rounds, for the wear.
    pub key: String,
    /// The class.
    pub class: Class,
    /// How many are left.
    pub count: i64,
    /// Damage of one per round.
    pub attack: i64,
    /// Shield of one, renewed every round.
    pub shield: i64,
    /// Structure of one.
    pub structure: i64,
}

/// The damage `groups` fire in one round.
#[must_use]
pub fn firepower(groups: &[Group]) -> i64 {
    groups
        .iter()
        .map(|group| group.count.saturating_mul(group.attack))
        .fold(0, i64::saturating_add)
}

/// What one group took of a round of fire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hit {
    /// Damage the shields caught.
    pub absorbed: i64,
    /// Damage that went through to the structure.
    pub taken: i64,
    /// Targets destroyed.
    pub lost: i64,
}

/// Fires `damage` at `targets` with the priority `focus` and the bonus
/// `bonus` (‰) when the favoured class is there. Returns the losses per key;
/// the wear of the groups is kept in `wear`.
pub fn fire(
    damage: i64,
    focus: Focus,
    bonus: i64,
    targets: &mut [Group],
    wear: &mut BTreeMap<String, i64>,
) -> BTreeMap<String, i64> {
    fire_hits(damage, focus, bonus, targets, wear)
        .into_iter()
        .filter(|(_, blow)| blow.lost > 0)
        .map(|(key, blow)| (key, blow.lost))
        .collect()
}

/// The damage that lands when `damage` is fired at `targets` with the
/// priority `focus`: the bonus `bonus` (‰) when the favoured class is there.
#[must_use]
pub fn boosted(damage: i64, focus: Focus, bonus: i64, targets: &[Group]) -> i64 {
    let favoured = focus.class();
    if targets.iter().any(|group| group.class == favoured && group.count > 0) {
        damage.saturating_mul(PER_MILLE + bonus) / PER_MILLE
    } else {
        damage
    }
}

/// Like [`fire`], but returns what every hit group took.
pub fn fire_hits(
    damage: i64,
    focus: Focus,
    bonus: i64,
    targets: &mut [Group],
    wear: &mut BTreeMap<String, i64>,
) -> BTreeMap<String, Hit> {
    let favoured = focus.class();
    let mut left = boosted(damage, focus, bonus, targets);
    let mut order: Vec<usize> = (0..targets.len()).collect();
    order.sort_by_key(|index| (targets[*index].class != favoured, targets[*index].class));
    let mut hits = BTreeMap::new();
    for index in order {
        let group = &mut targets[index];
        if left <= 0 {
            break;
        }
        if group.count <= 0 {
            continue;
        }
        let shields = group.count.saturating_mul(group.shield);
        let through = left - shields;
        let blow: &mut Hit = hits.entry(group.key.clone()).or_default();
        blow.absorbed = left.min(shields);
        left = 0;
        if through <= 0 {
            continue;
        }
        let structure = group.structure.max(1);
        let worn = wear.get(&group.key).copied().unwrap_or_default();
        let pool = worn.saturating_add(through);
        let lost = (pool / structure).min(group.count);
        let spent = lost.saturating_mul(structure);
        group.count -= lost;
        if group.count > 0 {
            wear.insert(group.key.clone(), pool - spent);
            blow.taken = through;
        } else {
            wear.remove(&group.key);
            left = pool - spent;
            blow.taken = (through - left).max(0);
        }
        blow.lost = lost;
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(key: &str, class: Class, count: i64, shield: i64, structure: i64) -> Group {
        Group {
            key: key.to_owned(),
            class,
            count,
            attack: 10,
            shield,
            structure,
        }
    }

    #[test]
    fn codes_and_texts() {
        for focus in Focus::ALL {
            assert_eq!(Focus::from_code(focus.code()), Some(*focus));
        }
        let texts: Vec<(&str, &str)> = Focus::ALL
            .iter()
            .map(|focus| (focus.label(), focus.meaning()))
            .collect();
        assert_eq!(
            texts,
            [
                ("Jäger zuerst", "nimmt dem Gegner die Abfangjäger"),
                ("Großkampfschiffe zuerst", "Feuer auf die Großkampfschiffe"),
                ("Türme zuerst", "bricht den Verteidigungsring"),
            ]
        );
        assert_eq!(Focus::from_code("x"), None);
        assert_eq!(Focus::Towers.class(), Class::Tower);
        assert_eq!(Focus::Large.class(), Class::Large);
        assert_eq!(Focus::Small.class(), Class::Small);
    }

    #[test]
    fn firepower_sums_every_group() {
        let groups = [group("a", Class::Small, 3, 0, 1), group("b", Class::Large, 2, 0, 1)];
        assert_eq!(firepower(&groups), 50);
        assert_eq!(firepower(&[]), 0);
    }

    #[test]
    fn shields_take_the_first_hits_then_structure_then_wear() {
        let mut wear = BTreeMap::new();
        let mut targets = [group("a", Class::Small, 3, 10, 100)];
        // 30 shield, 250 through: 2 lost, 50 wear
        let losses = fire(280, Focus::Large, 0, &mut targets, &mut wear);
        assert_eq!(losses, BTreeMap::from([("a".to_owned(), 2)]));
        assert_eq!(targets[0].count, 1);
        assert_eq!(wear["a"], 50);
        // next round: 10 shield, 50 through, 50 + 50 = 100: the last one goes
        let losses = fire(60, Focus::Large, 0, &mut targets, &mut wear);
        assert_eq!(losses["a"], 1);
        assert_eq!(targets[0].count, 0);
        assert_eq!(wear.len(), 0);
        assert_eq!(fire(500, Focus::Small, 0, &mut targets, &mut wear).len(), 0);
    }

    #[test]
    fn a_shield_alone_holds_a_weak_fire() {
        let mut wear = BTreeMap::new();
        let mut targets = [group("a", Class::Small, 2, 50, 100)];
        assert_eq!(fire(100, Focus::Small, 0, &mut targets, &mut wear).len(), 0);
        assert_eq!(targets[0].count, 2);
        assert_eq!(wear.len(), 0);
    }

    #[test]
    fn the_priority_goes_first_and_gets_its_bonus() {
        let mut wear = BTreeMap::new();
        let mut targets = [
            group("small", Class::Small, 10, 0, 100),
            group("tower", Class::Tower, 2, 0, 100),
            group("large", Class::Large, 2, 0, 100),
        ];
        // 300 * 1.5 = 450: both large ones, then 250 on the small ones
        let losses = fire(300, Focus::Large, 500, &mut targets, &mut wear);
        assert_eq!(losses["large"], 2);
        assert_eq!(losses["small"], 2);
        assert!(!losses.contains_key("tower"));
        assert_eq!(wear["small"], 50);
        // no large one left: no bonus, small before tower
        let losses = fire(1200, Focus::Large, 500, &mut targets, &mut wear);
        assert_eq!(losses["small"], 8);
        assert_eq!(losses["tower"], 2);
        assert_eq!(targets.iter().map(|group| group.count).sum::<i64>(), 0);
    }

    #[test]
    fn a_lost_group_hands_the_rest_on() {
        let mut wear = BTreeMap::from([("a".to_owned(), 60)]);
        let mut targets = [group("a", Class::Small, 1, 0, 100), group("b", Class::Small, 5, 0, 100)];
        let losses = fire(240, Focus::Small, 0, &mut targets, &mut wear);
        assert_eq!(losses["a"], 1);
        assert_eq!(losses["b"], 2);
        assert_eq!(wear["b"], 0);
        assert!(!wear.contains_key("a"));
    }

    #[test]
    fn a_target_without_structure_counts_as_one() {
        let mut wear = BTreeMap::new();
        let mut targets = [group("a", Class::Small, 3, 0, 0)];
        assert_eq!(fire(2, Focus::Small, 0, &mut targets, &mut wear)["a"], 2);
    }

    #[test]
    fn the_bonus_needs_a_living_favoured_group() {
        let mut wear = BTreeMap::new();
        let mut targets = [group("s", Class::Small, 0, 0, 10), group("l", Class::Large, 10, 0, 10)];
        let losses = fire(30, Focus::Small, 1000, &mut targets, &mut wear);
        assert_eq!(losses, BTreeMap::from([("l".to_owned(), 3)]), "no bonus: 30 damage");
    }

    #[test]
    fn a_wiped_group_hands_on_its_rest_and_keeps_no_wear() {
        let mut wear = BTreeMap::new();
        let mut targets = [group("a", Class::Small, 2, 0, 10), group("b", Class::Small, 5, 0, 10)];
        let losses = fire(45, Focus::Small, 0, &mut targets, &mut wear);
        assert_eq!(losses, BTreeMap::from([("a".to_owned(), 2), ("b".to_owned(), 2)]));
        assert_eq!(wear, BTreeMap::from([("b".to_owned(), 5)]));
    }

    #[test]
    fn a_wiped_group_took_only_what_it_could_hold() {
        let mut wear = BTreeMap::new();
        let mut targets = [group("a", Class::Small, 2, 0, 10), group("b", Class::Small, 5, 0, 10)];
        let hits = fire_hits(45, Focus::Small, 0, &mut targets, &mut wear);
        assert_eq!(hits["a"].taken, 20, "two ships of 10 hold 20, the rest goes on");
        assert_eq!(hits["b"].taken, 25);
    }

    #[test]
    fn a_scratch_is_no_loss() {
        let mut wear = BTreeMap::new();
        let mut targets = [group("a", Class::Small, 2, 0, 10)];
        let losses = fire(5, Focus::Small, 0, &mut targets, &mut wear);
        assert_eq!(losses.len(), 0);
        assert_eq!(wear, BTreeMap::from([("a".to_owned(), 5)]));
    }
}
