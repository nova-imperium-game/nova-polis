// The tests of the league (§91); compiled for tests only.
#[cfg(test)]
use polis_config::{GameMs, Param, Settings};

use super::hanse::{self, HanseCommand};
use super::hanse_tests::{VOSS, hanse, route, second, system, three};
use super::league;
use super::tests::{KALT, LEA, place};
use super::*;
use crate::guilds::{Doctrine, GuildId, Order};
use crate::world::Command;

fn guild(world: &mut World, settings: &Settings, doctrine: Doctrine) -> GuildId {
    for seat in [LEA, VOSS] {
        crate::research::teach(world, seat, crate::research::Tech::Communication3);
    }
    let found = Order::Found {
        player: LEA,
        name: "Bund".to_owned(),
        sigil: "BND".to_owned(),
        doctrine,
    };
    world.apply(settings, GameMs(0), &Command::Guild(found)).unwrap();
    let join = Order::Join {
        player: VOSS,
        guild: GuildId(1),
    };
    world.apply(settings, GameMs(0), &Command::Guild(join)).unwrap();
    GuildId(1)
}

fn grant(world: &mut World, settings: &Settings, good: Good) {
    hanse(
        world,
        settings,
        0,
        HanseCommand::Grant {
            player: KALT,
            market: system(3),
            good,
            holder: LEA,
        },
    )
    .unwrap();
}

#[test]
fn a_league_holds_together_by_rights_and_then_shares_them() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    let value = |param| settings.value(param, GameMs(0));
    let id = guild(&mut world, &settings, Doctrine::Hanse);
    assert_eq!(league::league_of(&world, LEA), Some(id));
    assert_eq!(league::league_of(&world, VOSS), Some(id));
    assert_eq!(league::league_of(&world, KALT), None);
    let base = value(Param::TradeLeagueCohesionBase);
    let start = league::cohesion(&world, &terms, id);
    assert_eq!((start.value, start.rights, start.undercuts), (base, 0, 0));
    grant(&mut world, &settings, Good::Adamant);
    let one = league::cohesion(&world, &terms, id);
    assert_eq!(one.value, base + value(Param::TradeLeagueCohesionPerRight));
    assert_eq!(one.rights, 1);
    assert!(!one.shared);
    assert!(!hanse::may_sell(&world, &terms, VOSS, system(3), Good::Adamant));
    grant(&mut world, &settings, Good::Promethium);
    let two = league::cohesion(&world, &terms, id);
    assert_eq!(two.value, base + 2 * value(Param::TradeLeagueCohesionPerRight));
    assert!(two.shared);
    assert!(hanse::may_sell(&world, &terms, VOSS, system(3), Good::Adamant));
    assert!(hanse::may_sell(&world, &terms, LEA, system(3), Good::Adamant));
    assert!(!hanse::may_sell(&world, &terms, KALT, system(3), Good::Adamant));
    assert_eq!(
        league::rights_by_holder(&world, &terms, id),
        std::collections::BTreeMap::from([(LEA, 2)])
    );
    // the rights end: the cohesion falls back
    let over = Terms::new(&settings, GameMs(value(Param::TradeRightMs)));
    assert_eq!(league::cohesion(&world, &over, id).rights, 0);
    assert_eq!(
        league::rights_by_holder(&world, &over, id),
        std::collections::BTreeMap::new()
    );
}

#[test]
fn members_who_sell_in_one_market_undercut_each_other() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    let value = |param| settings.value(param, GameMs(0));
    let id = guild(&mut world, &settings, Doctrine::Hanse);
    grant(&mut world, &settings, Good::Adamant);
    grant(&mut world, &settings, Good::Promethium);
    route(&mut world, &settings, LEA, place(1), place(4));
    assert_eq!(league::undercut(&world, id), Vec::new());
    route(&mut world, &settings, VOSS, second(4), place(3));
    assert_eq!(league::undercut(&world, id), Vec::new());
    route(&mut world, &settings, VOSS, second(4), place(4));
    assert_eq!(league::undercut(&world, id), vec![(system(4), Good::Adamant)]);
    let cut = league::cohesion(&world, &terms, id);
    assert_eq!(cut.undercuts, 1);
    assert_eq!(
        cut.value,
        value(Param::TradeLeagueCohesionBase) + 2 * value(Param::TradeLeagueCohesionPerRight)
            - value(Param::TradeLeagueCohesionPerUndercut)
    );
    assert!(!cut.shared);
    assert!(!hanse::may_sell(&world, &terms, VOSS, system(3), Good::Adamant));
}

#[test]
fn the_cohesion_stays_within_its_bounds_and_other_guilds_are_no_league() {
    let (mut world, mut settings) = three();
    settings
        .change(Param::TradeLeagueCohesionPerRight, 900, GameMs(0), true)
        .unwrap();
    let id = guild(&mut world, &settings, Doctrine::Hanse);
    grant(&mut world, &settings, Good::Adamant);
    let terms = Terms::new(&settings, GameMs(0));
    assert_eq!(
        league::cohesion(&world, &terms, id).value,
        settings.value(Param::TradeLeagueCohesionMax, GameMs(0))
    );
    settings
        .change(Param::TradeLeagueCohesionBase, 0, GameMs(0), true)
        .unwrap();
    settings
        .change(Param::TradeLeagueCohesionPerRight, 0, GameMs(0), true)
        .unwrap();
    route(&mut world, &settings, LEA, place(1), place(4));
    route(&mut world, &settings, VOSS, second(4), place(4));
    let terms = Terms::new(&settings, GameMs(0));
    assert_eq!(league::cohesion(&world, &terms, id).value, 0);

    let (mut other, settings) = three();
    guild(&mut other, &settings, Doctrine::Schwurbund);
    assert_eq!(league::league_of(&other, LEA), None);
    assert!(!league::shares_with(&other, &terms, VOSS, LEA));
}
