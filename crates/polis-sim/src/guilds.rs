//! The bots of missions and guilds: what a bot does when its strategy acts
//! in one of these systems. A bot takes a choice of an open mission; in the
//! guild it joins or founds one, pays the fee in full, in half or not at
//! all, answers the radio and calls for help, and as leader decides about
//! a member under suspicion.

use polis_config::{GameMs, Settings};
use polis_core::guilds::{self, Answer, Consequence, Doctrine, GuildId, Order, Reply, Sanction, Share};
use polis_core::missions::{self, possible};
use polis_core::rng::Rng;
use polis_core::{Command, PlayerId, World};

/// One element of `items`, drawn.
fn pick<T: Copy>(random: &mut Rng, items: &[T]) -> Option<T> {
    let count = u64::try_from(items.len()).ok()?;
    if count == 0 {
        return None;
    }
    items.get(usize::try_from(random.below(count)).ok()?).copied()
}

/// A choice of the first open mission that waits for a decision.
#[must_use]
pub fn mission(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<Command> {
    let journal = world.journals.get(&player)?;
    let (code, _) = journal.open.iter().find(|(_, open)| open.waiting.is_none())?;
    let step = missions::current_step(world, player, code)?;
    let able: Vec<usize> = step
        .choices
        .iter()
        .enumerate()
        .filter(|(_, choice)| possible(world, settings, moment, player, choice))
        .map(|(index, _)| index)
        .collect();
    let choice = pick(random, &able)?;
    Some(Command::Mission(missions::Order::Choose {
        player,
        mission: code.clone(),
        choice,
    }))
}

/// What the bot does in its guild, or how it gets one.
#[must_use]
pub fn guild(world: &World, moment: GameMs, player: PlayerId, random: &mut Rng) -> Option<Command> {
    let order = match guilds::guild_of(world, player) {
        None => world.guilds.keys().next().map_or_else(
            || Order::Found {
                player,
                name: format!("Gilde von Sitz {}", player.0),
                sigil: format!("G{}", player.0),
                doctrine: pick(random, Doctrine::ALL).unwrap_or(Doctrine::Hanse),
            },
            |first| Order::Join { player, guild: *first },
        ),
        Some(id) => member_order(world, moment, player, id, random)?,
    };
    Some(Command::Guild(order))
}

fn member_order(world: &World, moment: GameMs, player: PlayerId, id: GuildId, random: &mut Rng) -> Option<Order> {
    let found = world.guilds.get(&id)?;
    let member = found.members.get(&player)?;
    if member.asked {
        let reply = pick(random, &[Reply::PayRest, Reply::Explain, Reply::Silence])?;
        return Some(Order::Reply { player, reply });
    }
    if guilds::open_due(world, moment, player).is_some() {
        let share = pick(random, &[Share::Full, Share::Half, Share::Nothing])?;
        return Some(Order::Pay { player, share });
    }
    if found.leads(player)
        && let Some(suspect) = found.flagged.iter().next()
    {
        let sanctions = [
            Sanction::LookAway,
            Sanction::Apply(Consequence::Warning),
            Sanction::Apply(Consequence::Fine),
            Sanction::Apply(Consequence::Demotion),
            Sanction::Apply(Consequence::Expulsion),
        ];
        return Some(Order::Sanction {
            player,
            member: *suspect,
            sanction: pick(random, &sanctions)?,
        });
    }
    if let Some(call) = found
        .calls
        .iter()
        .find(|call| call.caller != player && call.until > moment && !call.answers.contains_key(&player))
    {
        let answers: &[Answer] = if found.doctrine == Doctrine::Hanse {
            &[Answer::Yes, Answer::ForPrice, Answer::No]
        } else {
            &[Answer::Yes, Answer::No]
        };
        return Some(Order::Answer {
            player,
            call: call.id,
            answer: pick(random, answers)?,
        });
    }
    let calling = found
        .calls
        .iter()
        .any(|call| call.caller == player && call.until > moment);
    (!calling).then(|| Order::Call {
        player,
        title: format!("Ruf von Sitz {}", player.0),
        text: "Mir fehlen Schiffe für einen Konvoi.".to_owned(),
        request: "Geleitschutz".to_owned(),
        reward: "Ein Anteil der Fracht".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use polis_core::guilds::Order as GuildOrder;

    use super::*;

    fn seats(count: u32) -> (World, Settings) {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        settings
            .change(polis_config::Param::MissionsEisOfferMs, 0, GameMs(0), false)
            .unwrap();
        for seat in 1..=count {
            world
                .apply(
                    &settings,
                    GameMs(0),
                    &Command::Join {
                        name: format!("Bot {seat}"),
                    },
                )
                .unwrap();
            polis_core::research::teach(&mut world, PlayerId(seat), polis_core::research::Tech::Communication3);
        }
        (world, settings)
    }

    #[test]
    fn the_first_bot_founds_the_others_join() {
        let (mut world, settings) = seats(2);
        let mut random = Rng::new(1);
        let first = guild(&world, GameMs(0), PlayerId(1), &mut random).unwrap();
        assert!(matches!(first, Command::Guild(GuildOrder::Found { .. })));
        world.apply(&settings, GameMs(0), &first).unwrap();
        let second = guild(&world, GameMs(0), PlayerId(2), &mut random).unwrap();
        assert_eq!(
            second,
            Command::Guild(GuildOrder::Join {
                player: PlayerId(2),
                guild: GuildId(1),
            })
        );
        world.apply(&settings, GameMs(0), &second).unwrap();
        // a member without anything to do calls for help, once
        let call = guild(&world, GameMs(0), PlayerId(2), &mut random).unwrap();
        assert!(matches!(call, Command::Guild(GuildOrder::Call { .. })));
        world.apply(&settings, GameMs(0), &call).unwrap();
        // the other answers it
        let answer = guild(&world, GameMs(0), PlayerId(1), &mut random).unwrap();
        assert!(matches!(answer, Command::Guild(GuildOrder::Answer { call: 1, .. })));
        world.apply(&settings, GameMs(0), &answer).unwrap();
        assert_eq!(
            guild(&world, GameMs(0), PlayerId(2), &mut random),
            None,
            "its call is open"
        );
    }

    #[test]
    fn a_call_counts_until_it_ends_and_only_ones_own_stops_calling() {
        let (mut world, settings) = seats(2);
        let mut random = Rng::new(1);
        for order in [
            GuildOrder::Found {
                player: PlayerId(1),
                name: "Eisenbund".to_owned(),
                sigil: "EIS".to_owned(),
                doctrine: Doctrine::Schwurbund,
            },
            GuildOrder::Join {
                player: PlayerId(2),
                guild: GuildId(1),
            },
        ] {
            world.apply(&settings, GameMs(0), &Command::Guild(order)).unwrap();
        }
        let call = guild(&world, GameMs(0), PlayerId(2), &mut random).unwrap();
        world.apply(&settings, GameMs(0), &call).unwrap();
        let until = world.guilds[&GuildId(1)].calls[0].until;
        // the call of another is open: the leader would answer it
        let open = guild(&world, GameMs(0), PlayerId(1), &mut random).unwrap();
        assert!(matches!(open, Command::Guild(GuildOrder::Answer { .. })), "{open:?}");
        // the call of another does not keep the leader from calling
        let mut answered = world.clone();
        answered.apply(&settings, GameMs(0), &open).unwrap();
        let own = guild(&answered, GameMs(0), PlayerId(1), &mut random).unwrap();
        assert!(matches!(own, Command::Guild(GuildOrder::Call { .. })), "{own:?}");
        // at its end the call is over: nobody answers it, its caller calls anew
        let late = guild(&world, until, PlayerId(1), &mut random).unwrap();
        assert!(matches!(late, Command::Guild(GuildOrder::Call { .. })), "{late:?}");
        let again = guild(&world, until, PlayerId(2), &mut random).unwrap();
        assert!(matches!(again, Command::Guild(GuildOrder::Call { .. })), "{again:?}");
    }

    #[test]
    fn a_bot_takes_a_choice_it_can_take() {
        let (mut world, settings) = seats(1);
        let mut random = Rng::new(4);
        let order = mission(&world, &settings, GameMs(0), PlayerId(1), &mut random).unwrap();
        world.apply(&settings, GameMs(0), &order).unwrap();
        assert_eq!(world.journals[&PlayerId(1)].open["eis"].history.len(), 1);
        assert_eq!(mission(&world, &settings, GameMs(0), PlayerId(9), &mut random), None);
    }

    #[test]
    fn nothing_is_drawn_from_nothing() {
        let mut random = Rng::new(1);
        assert_eq!(pick::<u8>(&mut random, &[]), None);
        assert_eq!(pick(&mut random, &[7]), Some(7));
    }
}
