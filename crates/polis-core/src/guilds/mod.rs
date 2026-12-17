//! Guilds of players (ideas sections 68 to 70): a doctrine, rules with
//! consequences the game does not enforce, the levy that each member pays in
//! full, half or not at all, the cash book that shows only what arrived,
//! the question in the guild radio, sanctions by the leadership by hand,
//! and calls for help between members.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

use crate::missions::{capital_adamant, take_adamant};
use crate::universe::{Good, PER_MILLE, Rates};
use crate::world::{EventKind, PlayerId, Refusal, World};

/// The number of a guild in the round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct GuildId(pub u32);

/// What a guild stands for; it presets rules and fee (section 68).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Doctrine {
    /// „Gewinn ist das höchste Gut“: help against payment.
    Hanse,
    /// „Einer für alle“: a call obliges.
    Schwurbund,
    /// „Niemand schuldet etwas“: no fee.
    FreieSterne,
}

/// A rule of a guild.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    /// Follow calls for help.
    Help,
    /// Pay the fee.
    Fee,
    /// Do not undercut members.
    Undercut,
    /// Report attacks.
    Report,
}

/// What a rule foresees for who breaks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Consequence {
    /// Verwarnung.
    Warning,
    /// Strafzahlung.
    Fine,
    /// Rangverlust.
    Demotion,
    /// Ausschluss.
    Expulsion,
}

/// What a guild asks of its members.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fee {
    /// A share of all exchange deals.
    Trades,
    /// A share of all income.
    Income,
    /// Nothing.
    Nothing,
}

/// The rank of a member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rank {
    /// Sets doctrine, rules and fee; sanctions.
    Leader,
    /// A full member.
    Member,
    /// After a loss of rank.
    Candidate,
}

/// How much of the fee a member pays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Share {
    /// All of it.
    Full,
    /// Half of it.
    Half,
    /// Nothing.
    Nothing,
}

/// The answer to the question in the guild radio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reply {
    /// Pays what is missing.
    PayRest,
    /// Explains (believed once).
    Explain,
    /// Says nothing.
    Silence,
}

/// What the leadership does about a member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sanction {
    /// One of the consequences.
    Apply(Consequence),
    /// Lets it rest.
    LookAway,
}

/// The answer to a call for help.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    /// Helps.
    Yes,
    /// Helps for a price (Hanse).
    ForPrice,
    /// Declines.
    No,
}

/// Whether a rule holds and what it foresees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RuleSetting {
    /// Whether the rule holds.
    pub holds: bool,
    /// What it foresees.
    pub consequence: Consequence,
}

/// The fee of one period for one member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Due {
    /// What is due.
    pub amount: i64,
    /// When it falls due.
    pub from: GameMs,
    /// Until when it can be paid.
    pub until: GameMs,
    /// What arrived, once settled.
    pub paid: Option<i64>,
}

/// A member of a guild.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Member {
    /// The rank.
    pub rank: Rank,
    /// How the guild stands to the member.
    pub standing: i64,
    /// What the member owes from short payments.
    pub short: i64,
    /// How suspicious the payments are.
    pub suspicion: i64,
    /// How often the member was sanctioned.
    pub sanctions: i64,
    /// Whether the guild asks the member in the radio.
    pub asked: bool,
    /// Whether an explanation was believed once.
    pub excused: bool,
    /// The fee by period.
    pub dues: BTreeMap<u64, Due>,
}

/// A call for help of a member.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Call {
    /// The number in the guild.
    pub id: u32,
    /// Who calls.
    pub caller: PlayerId,
    /// The title.
    pub title: String,
    /// What the caller wants and lacks.
    pub text: String,
    /// What is asked of each member.
    pub request: String,
    /// What the helper gets.
    pub reward: String,
    /// Until when.
    pub until: GameMs,
    /// The answers.
    pub answers: BTreeMap<PlayerId, Answer>,
}

/// An entry of what the guild remembers.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    /// When.
    pub moment: GameMs,
    /// What.
    pub text: String,
    /// Whom it concerns.
    pub about: Option<PlayerId>,
}

/// A guild.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Guild {
    /// The name.
    pub name: String,
    /// The sigil, e.g. `EIS`.
    pub sigil: String,
    /// The doctrine.
    pub doctrine: Doctrine,
    /// The rules.
    pub rules: BTreeMap<Rule, RuleSetting>,
    /// The fee.
    pub levy: Fee,
    /// The cash of the guild in Adamant.
    pub treasury: i64,
    /// The members.
    pub members: BTreeMap<PlayerId, Member>,
    /// The calls for help.
    pub calls: Vec<Call>,
    /// The next period whose fee is announced.
    pub next_period: u64,
    /// What the guild remembers, the newest first.
    pub memory: Vec<Entry>,
    /// Members the leadership must decide about.
    pub flagged: BTreeSet<PlayerId>,
}

/// What a player does in or with a guild.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Order {
    /// Founds a guild and leads it.
    Found {
        /// Who.
        player: PlayerId,
        /// The name.
        name: String,
        /// The sigil.
        sigil: String,
        /// The doctrine.
        doctrine: Doctrine,
    },
    /// Joins a guild.
    Join {
        /// Who.
        player: PlayerId,
        /// Which.
        guild: GuildId,
    },
    /// Leaves the guild.
    Leave {
        /// Who.
        player: PlayerId,
    },
    /// Sets the doctrine, with its rules and fee.
    SetDoctrine {
        /// Who (the leadership).
        player: PlayerId,
        /// The doctrine.
        doctrine: Doctrine,
    },
    /// Puts a rule on or off.
    SetRule {
        /// Who (the leadership).
        player: PlayerId,
        /// The rule.
        rule: Rule,
        /// Whether it holds.
        holds: bool,
    },
    /// Sets what a rule foresees.
    SetConsequence {
        /// Who (the leadership).
        player: PlayerId,
        /// The rule.
        rule: Rule,
        /// The consequence.
        consequence: Consequence,
    },
    /// Sets the fee.
    SetFee {
        /// Who (the leadership).
        player: PlayerId,
        /// The fee.
        levy: Fee,
    },
    /// Pays the fee that is due.
    Pay {
        /// Who.
        player: PlayerId,
        /// How much of it.
        share: Share,
    },
    /// Answers the question in the guild radio.
    Reply {
        /// Who.
        player: PlayerId,
        /// The answer.
        reply: Reply,
    },
    /// Decides about a member.
    Sanction {
        /// Who (the leadership).
        player: PlayerId,
        /// About whom.
        member: PlayerId,
        /// What.
        sanction: Sanction,
    },
    /// Calls the guild for help.
    Call {
        /// Who.
        player: PlayerId,
        /// The title.
        title: String,
        /// What the caller wants and lacks.
        text: String,
        /// What is asked of each member.
        request: String,
        /// What the helper gets.
        reward: String,
    },
    /// Answers a call.
    Answer {
        /// Who.
        player: PlayerId,
        /// The call.
        call: u32,
        /// The answer.
        answer: Answer,
    },
}

/// What happened in a guild.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Happened {
    /// A guild was founded.
    Founded {
        /// Who.
        player: PlayerId,
        /// The guild.
        guild: GuildId,
        /// The name.
        name: String,
    },
    /// A player joined.
    Joined {
        /// Who.
        player: PlayerId,
        /// The guild.
        guild: GuildId,
    },
    /// A player left or was expelled.
    Left {
        /// Who.
        player: PlayerId,
        /// The guild.
        guild: GuildId,
    },
    /// The leadership changed doctrine, a rule, a consequence or the fee.
    Politics {
        /// Who.
        player: PlayerId,
        /// The guild.
        guild: GuildId,
        /// What, as the guild remembers it.
        text: String,
    },
    /// A member paid the fee.
    Paid {
        /// Who.
        player: PlayerId,
        /// The guild.
        guild: GuildId,
        /// What was due.
        owed: i64,
        /// What arrived.
        paid: i64,
    },
    /// A member answered in the radio.
    Replied {
        /// Who.
        player: PlayerId,
        /// The answer.
        reply: Reply,
    },
    /// The leadership decided about a member.
    Sanctioned {
        /// Who decided.
        player: PlayerId,
        /// About whom.
        member: PlayerId,
        /// What.
        sanction: Sanction,
    },
    /// A member called for help.
    Called {
        /// Who.
        player: PlayerId,
        /// The call.
        call: u32,
        /// Its title.
        title: String,
    },
    /// A member answered a call.
    Answered {
        /// Who.
        player: PlayerId,
        /// The call.
        call: u32,
        /// The answer.
        answer: Answer,
    },
}

impl Doctrine {
    /// Every doctrine.
    pub const ALL: &[Doctrine] = &[Doctrine::Hanse, Doctrine::Schwurbund, Doctrine::FreieSterne];

    /// The name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Doctrine::Hanse => "Hanse",
            Doctrine::Schwurbund => "Schwurbund",
            Doctrine::FreieSterne => "Freie Sterne",
        }
    }

    /// The motto.
    #[must_use]
    pub fn motto(self) -> &'static str {
        match self {
            Doctrine::Hanse => "Gewinn ist das höchste Gut",
            Doctrine::Schwurbund => "Einer für alle",
            Doctrine::FreieSterne => "Niemand schuldet etwas",
        }
    }

    /// What it means.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Doctrine::Hanse => {
                "Jeder löst seine Probleme allein. Hilfe gibt es gegen Bezahlung. Wer Mitglieder unterbietet, fliegt."
            }
            Doctrine::Schwurbund => {
                "Ein Hilferuf verpflichtet. Große Missionen trägt die Gilde gemeinsam. Wer fehlt, verliert seinen Rang."
            }
            Doctrine::FreieSterne => {
                "Ein loser Bund für Sicht und Funk. Wer hilft, hilft freiwillig. Es gibt keine Abgabe."
            }
        }
    }

    /// The code in `data-a`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Doctrine::Hanse => "hanse",
            Doctrine::Schwurbund => "bund",
            Doctrine::FreieSterne => "frei",
        }
    }

    /// The doctrine of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|doctrine| doctrine.code() == code)
    }

    /// The fee it presets.
    #[must_use]
    pub fn levy(self) -> Fee {
        match self {
            Doctrine::Hanse => Fee::Trades,
            Doctrine::Schwurbund => Fee::Income,
            Doctrine::FreieSterne => Fee::Nothing,
        }
    }

    /// The rules it presets.
    #[must_use]
    pub fn rules(self) -> BTreeMap<Rule, RuleSetting> {
        let setting = |holds, consequence| RuleSetting { holds, consequence };
        let (help, levy, undercut, report) = match self {
            Doctrine::Hanse => (
                setting(false, Consequence::Warning),
                setting(true, Consequence::Fine),
                setting(true, Consequence::Expulsion),
                setting(false, Consequence::Warning),
            ),
            Doctrine::Schwurbund => (
                setting(true, Consequence::Demotion),
                setting(true, Consequence::Warning),
                setting(false, Consequence::Warning),
                setting(true, Consequence::Warning),
            ),
            Doctrine::FreieSterne => (
                setting(false, Consequence::Warning),
                setting(false, Consequence::Warning),
                setting(false, Consequence::Warning),
                setting(false, Consequence::Warning),
            ),
        };
        BTreeMap::from([
            (Rule::Help, help),
            (Rule::Fee, levy),
            (Rule::Undercut, undercut),
            (Rule::Report, report),
        ])
    }
}

impl Rule {
    /// Every rule.
    pub const ALL: &[Rule] = &[Rule::Help, Rule::Fee, Rule::Undercut, Rule::Report];

    /// The name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Rule::Help => "Hilferufen folgen",
            Rule::Fee => "Gildenabgabe zahlen",
            Rule::Undercut => "Keine Mitglieder unterbieten",
            Rule::Report => "Angriffe melden",
        }
    }

    /// What it asks.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Rule::Help => "Wer gerufen wird und kann, schickt Schiffe oder Rohstoffe.",
            Rule::Fee => "Jeder zahlt den festgelegten Anteil in die Gildenkasse.",
            Rule::Undercut => "Wer an der Börse billiger anbietet als ein Mitglied, schadet der Gilde.",
            Rule::Report => "Wer angreift oder angegriffen wird, sagt es im Funk.",
        }
    }

    /// The code in `data-a`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Rule::Help => "hilfe",
            Rule::Fee => "abgabe",
            Rule::Undercut => "unter",
            Rule::Report => "meld",
        }
    }

    /// The rule of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|rule| rule.code() == code)
    }
}

impl Consequence {
    /// Every consequence, mildest first.
    pub const ALL: &[Consequence] = &[
        Consequence::Warning,
        Consequence::Fine,
        Consequence::Demotion,
        Consequence::Expulsion,
    ];

    /// The name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Consequence::Warning => "Verwarnung",
            Consequence::Fine => "Strafzahlung",
            Consequence::Demotion => "Rangverlust",
            Consequence::Expulsion => "Ausschluss",
        }
    }

    /// The code in `data-a`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Consequence::Warning => "warn",
            Consequence::Fine => "straf",
            Consequence::Demotion => "rang",
            Consequence::Expulsion => "aus",
        }
    }

    /// The consequence of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|consequence| consequence.code() == code)
    }

    /// The next harder one, after the hardest the mildest.
    #[must_use]
    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|known| *known == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

impl Fee {
    /// Every fee.
    pub const ALL: &[Fee] = &[Fee::Trades, Fee::Income, Fee::Nothing];

    /// The share of its base in ‰.
    #[must_use]
    pub fn permille(self, settings: &Settings, moment: GameMs) -> i64 {
        match self {
            Fee::Trades => settings.value(Param::GuildsFeeTradesPermille, moment),
            Fee::Income => settings.value(Param::GuildsFeeIncomePermille, moment),
            Fee::Nothing => 0,
        }
    }

    /// „1 % aller Einnahmen“.
    #[must_use]
    pub fn label(self, settings: &Settings, moment: GameMs) -> String {
        let percent = percent(self.permille(settings, moment));
        match self {
            Fee::Trades => format!("{percent} % aller Tauschgeschäfte"),
            Fee::Income => format!("{percent} % aller Einnahmen"),
            Fee::Nothing => "Keine Abgabe".to_owned(),
        }
    }

    /// The code in `data-a`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Fee::Trades => "tausch",
            Fee::Income => "ein",
            Fee::Nothing => "none",
        }
    }

    /// The fee of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|levy| levy.code() == code)
    }
}

/// A share in ‰ written as percent: one decimal place less („10“ ‰ is
/// „1“ %, „5“ ‰ is „0,5“ %).
#[must_use]
pub fn percent(permille: i64) -> String {
    let digits = permille.max(0).to_string();
    let (whole, tenth) = digits.split_at(digits.len() - 1);
    let whole = if whole.is_empty() { "0" } else { whole };
    if tenth == "0" {
        whole.to_owned()
    } else {
        format!("{whole},{tenth}")
    }
}

impl Share {
    /// What arrives of `amount`.
    #[must_use]
    pub fn portion(self, amount: i64, settings: &Settings, moment: GameMs) -> i64 {
        match self {
            Share::Full => amount,
            Share::Half => amount.saturating_mul(settings.value(Param::GuildsHalfPermille, moment)) / PER_MILLE,
            Share::Nothing => 0,
        }
    }

    /// The code in `data-a`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Share::Full => "alles",
            Share::Half => "haelfte",
            Share::Nothing => "nichts",
        }
    }

    /// The share of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        [Share::Full, Share::Half, Share::Nothing]
            .into_iter()
            .find(|share| share.code() == code)
    }
}

impl Guild {
    /// The setting of `rule`.
    #[must_use]
    pub fn rule(&self, rule: Rule) -> RuleSetting {
        self.rules.get(&rule).copied().unwrap_or(RuleSetting {
            holds: false,
            consequence: Consequence::Warning,
        })
    }

    /// Whether `player` leads the guild.
    #[must_use]
    pub fn leads(&self, player: PlayerId) -> bool {
        self.members
            .get(&player)
            .is_some_and(|member| member.rank == Rank::Leader)
    }

    fn remember(&mut self, settings: &Settings, moment: GameMs, text: String, about: Option<PlayerId>) {
        self.memory.insert(0, Entry { moment, text, about });
        let keep = usize::try_from(settings.value(Param::GuildsLogEntries, moment)).unwrap_or(usize::MAX);
        self.memory.truncate(keep);
    }
}

/// The period whose fee falls due at its end: the due moment of period `k`.
#[must_use]
pub fn due_moment(settings: &Settings, period: u64) -> GameMs {
    let length = settings.value(Param::GuildsFeePeriodMs, GameMs::default()).max(1);
    GameMs(length.saturating_mul(i64::try_from(period).unwrap_or(i64::MAX).saturating_add(1)))
}

/// When the fee of `period` is announced.
#[must_use]
pub fn announce_moment(settings: &Settings, period: u64) -> GameMs {
    let owed = due_moment(settings, period);
    GameMs(owed.0 - settings.value(Param::GuildsFeeNoticeMs, owed))
}

/// When the fee of `period` can no longer be paid.
#[must_use]
pub fn deadline_moment(settings: &Settings, period: u64) -> GameMs {
    let owed = due_moment(settings, period);
    GameMs(owed.0.saturating_add(settings.value(Param::GuildsFeeWindowMs, owed)))
}

/// The first period whose announcement lies at or after `moment`.
#[must_use]
pub fn first_period(settings: &Settings, moment: GameMs) -> u64 {
    let mut period = 0;
    while announce_moment(settings, period) < moment {
        period += 1;
    }
    period
}

/// The guild of `player`.
#[must_use]
pub fn guild_of(world: &World, player: PlayerId) -> Option<GuildId> {
    world
        .guilds
        .iter()
        .find(|(_, guild)| guild.members.contains_key(&player))
        .map(|(id, _)| *id)
}

/// Raises (or lowers) the standing of `player` in the own guild.
pub fn raise_standing(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId, change: i64) {
    let Some(id) = guild_of(world, player) else {
        return;
    };
    if let Some(member) = world
        .guilds
        .get_mut(&id)
        .and_then(|guild| guild.members.get_mut(&player))
    {
        member.standing = clamp_standing(settings, moment, member.standing.saturating_add(change));
    }
}

fn clamp_standing(settings: &Settings, moment: GameMs, standing: i64) -> i64 {
    standing.clamp(0, settings.value(Param::GuildsStandingMax, moment))
}

/// What `player` earns in Adamant in one fee period at `moment`.
#[must_use]
pub fn income(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> i64 {
    let rates = Rates::valid_at(settings, moment);
    let per_tick: i64 = world
        .universe
        .worlds_of(player)
        .map(|(_, planet)| planet.output(Good::Adamant, &rates))
        .sum();
    let ticks = settings.value(Param::GuildsFeePeriodMs, moment) / settings.value(Param::ClockTickMs, moment).max(1);
    per_tick.saturating_mul(ticks)
}

/// The next moment a guild moves by itself: an announcement or a deadline.
#[must_use]
pub fn next_due(world: &World, settings: &Settings) -> Option<GameMs> {
    world
        .guilds
        .values()
        .flat_map(|guild| {
            let open = guild
                .members
                .values()
                .flat_map(|member| {
                    member
                        .dues
                        .iter()
                        .filter(|(_, owed)| owed.paid.is_none())
                        .map(|(_, owed)| owed.until)
                })
                .min();
            [Some(announce_moment(settings, guild.next_period)), open]
        })
        .flatten()
        .min()
}

/// Lets everything due at `moment` happen: announces the fee of the next
/// period and settles every fee whose deadline passed as not paid.
pub fn settle(world: &mut World, settings: &Settings, moment: GameMs) {
    let guild_ids: Vec<GuildId> = world.guilds.keys().copied().collect();
    for id in guild_ids {
        let Some(guild) = world.guilds.get(&id) else {
            continue;
        };
        let period = guild.next_period;
        if announce_moment(settings, period) <= moment {
            let levy = guild.levy;
            let seats: Vec<PlayerId> = guild.members.keys().copied().collect();
            let announced = announce_moment(settings, period);
            let amounts: Vec<(PlayerId, i64)> = seats
                .iter()
                .map(|seat| {
                    let base = match levy {
                        Fee::Income => income(world, settings, announced, *seat),
                        Fee::Trades | Fee::Nothing => 0,
                    };
                    (
                        *seat,
                        base.saturating_mul(levy.permille(settings, announced)) / PER_MILLE,
                    )
                })
                .collect();
            if let Some(guild) = world.guilds.get_mut(&id) {
                guild.next_period = period + 1;
                for (seat, amount) in amounts {
                    if let Some(member) = guild.members.get_mut(&seat).filter(|_| amount > 0) {
                        member.dues.insert(
                            period,
                            Due {
                                amount,
                                from: due_moment(settings, period),
                                until: deadline_moment(settings, period),
                                paid: None,
                            },
                        );
                    }
                }
            }
        }
        let overdue: Vec<(PlayerId, u64)> = world.guilds.get(&id).map_or_else(Vec::new, |guild| {
            guild
                .members
                .iter()
                .flat_map(|(seat, member)| {
                    member
                        .dues
                        .iter()
                        .filter(|(_, owed)| owed.paid.is_none() && owed.until <= moment)
                        .map(|(period, _)| (*seat, *period))
                })
                .collect()
        });
        for (seat, period) in overdue {
            book(world, settings, moment, id, seat, period, 0);
        }
    }
}

/// Books what arrived of the fee of `period` from `player`.
fn book(world: &mut World, settings: &Settings, moment: GameMs, id: GuildId, player: PlayerId, period: u64, paid: i64) {
    let Some(guild) = world.guilds.get_mut(&id) else {
        return;
    };
    let fee_rule = guild.rule(Rule::Fee);
    let Some(member) = guild.members.get_mut(&player) else {
        return;
    };
    let Some(owed) = member.dues.get_mut(&period) else {
        return;
    };
    owed.paid = Some(paid);
    let amount = owed.amount;
    guild.treasury = guild.treasury.saturating_add(paid);
    member.short = member.short.saturating_add(amount - paid);
    if paid < amount {
        let gain = if paid == 0 {
            settings.value(Param::GuildsSuspicionNothing, moment)
        } else {
            settings.value(Param::GuildsSuspicionHalf, moment)
        };
        member.suspicion = member.suspicion.saturating_add(gain);
    } else {
        member.suspicion = 0;
    }
    let asked = member.suspicion >= settings.value(Param::GuildsSuspicionThreshold, moment);
    if asked {
        member.suspicion = 0;
        member.asked = true;
    }
    let keep = u64::try_from(settings.value(Param::GuildsLedgerPeriods, moment)).unwrap_or(u64::MAX);
    member.dues.retain(|kept, _| kept.saturating_add(keep) > period);
    if asked {
        let rule = if fee_rule.holds {
            format!(" Eure Regel sieht vor: {}.", fee_rule.consequence.label())
        } else {
            String::new()
        };
        guild.remember(
            settings,
            moment,
            format!("In der Kasse fehlt ein Anteil. Die Gilde fragt im Funk nach.{rule}"),
            Some(player),
        );
    }
}

fn leader_guild(world: &World, player: PlayerId) -> Result<GuildId, Refusal> {
    let id = guild_of(world, player).ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
    if world.guilds.get(&id).is_some_and(|guild| guild.leads(player)) {
        Ok(id)
    } else {
        Err(Refusal::NotAllowed("Nur die Leitung entscheidet das"))
    }
}

fn text_ok(settings: &Settings, moment: GameMs, text: &str, limit: Param) -> bool {
    let length = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
    !text.trim().is_empty() && length <= settings.value(limit, moment)
}

/// The fee period currently due for `player`: due and not yet settled.
#[must_use]
pub fn open_due(world: &World, moment: GameMs, player: PlayerId) -> Option<(u64, Due)> {
    let id = guild_of(world, player)?;
    world
        .guilds
        .get(&id)?
        .members
        .get(&player)?
        .dues
        .iter()
        .find(|(_, owed)| owed.paid.is_none() && owed.from <= moment)
        .map(|(period, owed)| (*period, *owed))
}

/// Carries out an order of a player.
///
/// # Errors
///
/// Refuses what the rules do not allow: a second guild, politics without
/// leading, a fee that is not due, a reply nobody asked for, an answer to an
/// own or a closed call.
#[expect(clippy::too_many_lines, reason = "one arm per order, each short")]
pub fn apply(world: &mut World, settings: &Settings, moment: GameMs, order: &Order) -> Result<Vec<EventKind>, Refusal> {
    let event = |happened| Ok(vec![EventKind::Guild(happened)]);
    match order {
        Order::Found {
            player,
            name,
            sigil,
            doctrine,
        } => {
            opened(world, *player)?;
            if guild_of(world, *player).is_some() {
                return Err(Refusal::NotAllowed("Du bist schon in einer Gilde"));
            }
            if !text_ok(settings, moment, name, Param::GuildsNameMaxChars)
                || !text_ok(settings, moment, sigil, Param::GuildsTagMaxChars)
                || world
                    .guilds
                    .values()
                    .any(|guild| guild.name == *name || guild.sigil == *sigil)
            {
                return Err(Refusal::BadName);
            }
            let id = GuildId(world.guilds.keys().next_back().map_or(1, |last| last.0 + 1));
            let member = new_member(settings, moment, Rank::Leader);
            world.guilds.insert(
                id,
                Guild {
                    name: name.clone(),
                    sigil: sigil.clone(),
                    doctrine: *doctrine,
                    rules: doctrine.rules(),
                    levy: doctrine.levy(),
                    treasury: 0,
                    members: BTreeMap::from([(*player, member)]),
                    calls: Vec::new(),
                    next_period: first_period(settings, moment),
                    memory: Vec::new(),
                    flagged: BTreeSet::new(),
                },
            );
            event(Happened::Founded {
                player: *player,
                guild: id,
                name: name.clone(),
            })
        }
        Order::Join { player, guild } => {
            opened(world, *player)?;
            if guild_of(world, *player).is_some() {
                return Err(Refusal::NotAllowed("Du bist schon in einer Gilde"));
            }
            let found = world
                .guilds
                .get_mut(guild)
                .ok_or(Refusal::NotAllowed("Diese Gilde gibt es nicht"))?;
            found
                .members
                .insert(*player, new_member(settings, moment, Rank::Member));
            event(Happened::Joined {
                player: *player,
                guild: *guild,
            })
        }
        Order::Leave { player } => {
            let id = guild_of(world, *player).ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
            leave(world, id, *player);
            event(Happened::Left {
                player: *player,
                guild: id,
            })
        }
        Order::SetDoctrine { player, doctrine } => {
            let id = leader_guild(world, *player)?;
            politics(world, settings, moment, id, *player, |guild| {
                guild.doctrine = *doctrine;
                guild.rules = doctrine.rules();
                guild.levy = doctrine.levy();
                format!("Neue Lehre: {}. {}.", doctrine.label(), doctrine.motto())
            })
        }
        Order::SetRule { player, rule, holds } => {
            let id = leader_guild(world, *player)?;
            politics(world, settings, moment, id, *player, |guild| {
                let mut setting = guild.rule(*rule);
                setting.holds = *holds;
                guild.rules.insert(*rule, setting);
                format!(
                    "Die Regel „{}“ {}.",
                    rule.label(),
                    if *holds { "gilt jetzt" } else { "ist aufgehoben" }
                )
            })
        }
        Order::SetConsequence {
            player,
            rule,
            consequence,
        } => {
            let id = leader_guild(world, *player)?;
            politics(world, settings, moment, id, *player, |guild| {
                let mut setting = guild.rule(*rule);
                setting.consequence = *consequence;
                guild.rules.insert(*rule, setting);
                format!("Wer „{}“ bricht: {}.", rule.label(), consequence.label())
            })
        }
        Order::SetFee { player, levy } => {
            let id = leader_guild(world, *player)?;
            let label = levy.label(settings, moment);
            politics(world, settings, moment, id, *player, |guild| {
                guild.levy = *levy;
                format!("Die Gildenabgabe ist jetzt: {label}.")
            })
        }
        Order::Pay { player, share } => {
            let id = guild_of(world, *player).ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
            let (period, owed) =
                open_due(world, moment, *player).ok_or(Refusal::NotAllowed("Gerade ist keine Abgabe fällig"))?;
            let paid = take_adamant(world, *player, share.portion(owed.amount, settings, moment));
            book(world, settings, moment, id, *player, period, paid);
            event(Happened::Paid {
                player: *player,
                guild: id,
                owed: owed.amount,
                paid,
            })
        }
        Order::Reply { player, reply } => {
            let id = guild_of(world, *player).ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
            let asked = world
                .guilds
                .get(&id)
                .and_then(|guild| guild.members.get(player))
                .is_some_and(|member| member.asked);
            if !asked {
                return Err(Refusal::NotAllowed("Niemand fragt dich gerade"));
            }
            answer_question(world, settings, moment, id, *player, *reply);
            event(Happened::Replied {
                player: *player,
                reply: *reply,
            })
        }
        Order::Sanction {
            player,
            member,
            sanction,
        } => {
            let id = leader_guild(world, *player)?;
            if member == player
                || !world
                    .guilds
                    .get(&id)
                    .is_some_and(|guild| guild.members.contains_key(member))
            {
                return Err(Refusal::NotAllowed("Darüber entscheidest du nicht"));
            }
            sanction_member(world, settings, moment, id, *member, *sanction);
            event(Happened::Sanctioned {
                player: *player,
                member: *member,
                sanction: *sanction,
            })
        }
        Order::Call {
            player,
            title,
            text,
            request,
            reward,
        } => {
            let id = guild_of(world, *player).ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
            if [title, text, request, reward]
                .iter()
                .any(|part| !text_ok(settings, moment, part, Param::GuildsTextMaxChars))
            {
                return Err(Refusal::BadName);
            }
            let until = GameMs(moment.0.saturating_add(settings.value(Param::GuildsCallMs, moment)));
            let guild = world
                .guilds
                .get_mut(&id)
                .ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
            let call = guild.calls.iter().map(|call| call.id).max().unwrap_or(0) + 1;
            guild.calls.push(Call {
                id: call,
                caller: *player,
                title: title.clone(),
                text: text.clone(),
                request: request.clone(),
                reward: reward.clone(),
                until,
                answers: BTreeMap::new(),
            });
            event(Happened::Called {
                player: *player,
                call,
                title: title.clone(),
            })
        }
        Order::Answer { player, call, answer } => {
            let id = guild_of(world, *player).ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
            answer_call(world, settings, moment, id, *player, *call, *answer)?;
            event(Happened::Answered {
                player: *player,
                call: *call,
                answer: *answer,
            })
        }
    }
}

/// Guilds open with the satellites: the player must know Kommunikation 3.
fn opened(world: &World, player: PlayerId) -> Result<(), Refusal> {
    known(world, player)?;
    if crate::research::knows(world, player, crate::research::Tech::Communication3) {
        Ok(())
    } else {
        Err(Refusal::NotAllowed("Gilden öffnen sich erst mit Kommunikation 3"))
    }
}

fn known(world: &World, player: PlayerId) -> Result<(), Refusal> {
    if world.players.contains_key(&player) {
        Ok(())
    } else {
        Err(Refusal::UnknownPlayer)
    }
}

fn new_member(settings: &Settings, moment: GameMs, rank: Rank) -> Member {
    Member {
        rank,
        standing: settings.value(Param::GuildsStandingStart, moment),
        short: 0,
        suspicion: 0,
        sanctions: 0,
        asked: false,
        excused: false,
        dues: BTreeMap::new(),
    }
}

fn leave(world: &mut World, id: GuildId, player: PlayerId) {
    let Some(guild) = world.guilds.get_mut(&id) else {
        return;
    };
    guild.members.remove(&player);
    guild.flagged.remove(&player);
    if guild.members.is_empty() {
        world.guilds.remove(&id);
    } else if !guild.members.values().any(|member| member.rank == Rank::Leader)
        && let Some(heir) = guild
            .members
            .iter_mut()
            .max_by_key(|(seat, member)| (member.standing, std::cmp::Reverse(**seat)))
    {
        heir.1.rank = Rank::Leader;
    }
}

fn politics(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    id: GuildId,
    player: PlayerId,
    change: impl FnOnce(&mut Guild) -> String,
) -> Result<Vec<EventKind>, Refusal> {
    let guild = world
        .guilds
        .get_mut(&id)
        .ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
    let text = change(guild);
    guild.remember(settings, moment, text.clone(), None);
    Ok(vec![EventKind::Guild(Happened::Politics {
        player,
        guild: id,
        text,
    })])
}

fn answer_question(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    id: GuildId,
    player: PlayerId,
    reply: Reply,
) {
    let short = world
        .guilds
        .get(&id)
        .and_then(|guild| guild.members.get(&player))
        .map_or(0, |member| member.short);
    let paid = if reply == Reply::PayRest {
        take_adamant(world, player, short)
    } else {
        0
    };
    let Some(guild) = world.guilds.get_mut(&id) else {
        return;
    };
    let Some(member) = guild.members.get_mut(&player) else {
        return;
    };
    member.asked = false;
    let (change, text, flag) = match reply {
        Reply::PayRest => {
            member.short -= paid;
            (
                settings.value(Param::GuildsPayRestStanding, moment),
                format!("Zahlt {paid} Adamant nach. Damit ist es erledigt."),
                false,
            )
        }
        Reply::Explain if !member.excused => {
            member.excused = true;
            (
                -settings.value(Param::GuildsExplainStanding, moment),
                "Erklärt den Fehlbetrag. Die Gilde nimmt es hin, dieses Mal.".to_owned(),
                false,
            )
        }
        Reply::Explain => (
            -settings.value(Param::GuildsSilenceStanding, moment),
            "Erklärt es wieder. Man glaubt es nicht mehr. Die Leitung muss entscheiden.".to_owned(),
            true,
        ),
        Reply::Silence => (
            -settings.value(Param::GuildsSilenceStanding, moment),
            "Schweigt. Die Leitung muss entscheiden.".to_owned(),
            true,
        ),
    };
    member.standing = clamp_standing(settings, moment, member.standing.saturating_add(change));
    guild.treasury = guild.treasury.saturating_add(paid);
    if flag {
        guild.flagged.insert(player);
    }
    guild.remember(settings, moment, text, Some(player));
}

fn sanction_member(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    id: GuildId,
    member: PlayerId,
    sanction: Sanction,
) {
    let short = world
        .guilds
        .get(&id)
        .and_then(|guild| guild.members.get(&member))
        .map_or(0, |found| found.short);
    let fine = match sanction {
        Sanction::Apply(Consequence::Fine) => take_adamant(
            world,
            member,
            short
                .saturating_mul(settings.value(Param::GuildsFineFactor, moment))
                .max(settings.value(Param::GuildsFineMinimum, moment)),
        ),
        _ => 0,
    };
    if sanction == Sanction::Apply(Consequence::Expulsion) {
        leave(world, id, member);
        if let Some(guild) = world.guilds.get_mut(&id) {
            guild.remember(
                settings,
                moment,
                "Wurde ausgeschlossen. Er kennt eure Routen.".to_owned(),
                Some(member),
            );
        }
        return;
    }
    let Some(guild) = world.guilds.get_mut(&id) else {
        return;
    };
    guild.flagged.remove(&member);
    guild.treasury = guild.treasury.saturating_add(fine);
    let Some(found) = guild.members.get_mut(&member) else {
        return;
    };
    let (loss, text) = match sanction {
        Sanction::Apply(Consequence::Warning) => (
            settings.value(Param::GuildsWarningStanding, moment),
            "Wird verwarnt.".to_owned(),
        ),
        Sanction::Apply(Consequence::Fine) => {
            found.short = 0;
            (
                settings.value(Param::GuildsFineStanding, moment),
                format!("Zahlt {fine} Adamant Strafe."),
            )
        }
        Sanction::Apply(Consequence::Demotion | Consequence::Expulsion) => {
            found.rank = Rank::Candidate;
            (
                settings.value(Param::GuildsDemotionStanding, moment),
                "Verliert den Rang.".to_owned(),
            )
        }
        Sanction::LookAway => (0, "Die Leitung lässt es ruhen.".to_owned()),
    };
    if sanction != Sanction::LookAway {
        found.sanctions += 1;
    }
    found.standing = clamp_standing(settings, moment, found.standing - loss);
    guild.remember(settings, moment, text, Some(member));
}

/// What an answer does to the standing of the helper and of the caller.
#[must_use]
pub fn answer_effect(guild: &Guild, settings: &Settings, moment: GameMs, answer: Answer) -> (i64, i64) {
    match answer {
        Answer::Yes => (
            settings.value(Param::GuildsCallYesSelf, moment),
            settings.value(Param::GuildsCallYesCaller, moment),
        ),
        Answer::ForPrice => (
            settings.value(Param::GuildsCallPriceSelf, moment),
            settings.value(Param::GuildsCallPriceCaller, moment),
        ),
        Answer::No => (
            -settings.value(
                if guild.rule(Rule::Help).holds {
                    Param::GuildsCallNoRuleSelf
                } else {
                    Param::GuildsCallNoSelf
                },
                moment,
            ),
            -settings.value(Param::GuildsCallNoCaller, moment),
        ),
    }
}

fn answer_call(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    id: GuildId,
    player: PlayerId,
    call: u32,
    answer: Answer,
) -> Result<(), Refusal> {
    let guild = world
        .guilds
        .get_mut(&id)
        .ok_or(Refusal::NotAllowed("Du bist in keiner Gilde"))?;
    if answer == Answer::ForPrice && guild.doctrine != Doctrine::Hanse {
        return Err(Refusal::NotAllowed("Gegen Bezahlung hilft man nur in der Hanse"));
    }
    let (own, theirs) = answer_effect(guild, settings, moment, answer);
    let found = guild
        .calls
        .iter_mut()
        .find(|found| found.id == call)
        .ok_or(Refusal::NotAllowed("Diesen Ruf gibt es nicht"))?;
    if found.caller == player || found.until <= moment || found.answers.contains_key(&player) {
        return Err(Refusal::NotAllowed("Auf diesen Ruf kannst du nicht antworten"));
    }
    found.answers.insert(player, answer);
    let caller = found.caller;
    let title = found.title.clone();
    for (seat, change) in [(player, own), (caller, theirs)] {
        if let Some(member) = guild.members.get_mut(&seat) {
            member.standing = clamp_standing(settings, moment, member.standing.saturating_add(change));
        }
    }
    let text = match answer {
        Answer::Yes => format!("Hilft bei „{title}“."),
        Answer::ForPrice => format!("Hilft bei „{title}“ gegen Bezahlung."),
        Answer::No if guild.rule(Rule::Help).holds => {
            format!("Sagt bei „{title}“ ab. Das bricht die Regel „Hilferufen folgen“.")
        }
        Answer::No => format!("Sagt bei „{title}“ ab."),
    };
    guild.remember(settings, moment, text, Some(player));
    Ok(())
}

/// Whether the fee of `player` will be covered: the capital holds enough.
#[must_use]
pub fn covered(world: &World, player: PlayerId, amount: i64) -> bool {
    capital_adamant(world, player) >= amount
}

#[cfg(test)]
mod tests {
    #![expect(clippy::too_many_lines, reason = "a test tells one story of a guild")]

    use polis_config::{GameMs, Param, Settings};

    use super::*;
    use crate::universe::Facility;
    use crate::world::Command;

    const LEA: PlayerId = PlayerId(1);
    const GORRIM: PlayerId = PlayerId(2);
    const TORVIK: PlayerId = PlayerId(3);

    fn value(settings: &Settings, param: Param) -> i64 {
        settings.value(param, GameMs(0))
    }

    /// Lea founds the Eisenbund (Schwurbund), Gorrim and Torvik join.
    fn guild() -> (World, Settings) {
        let mut world = World::default();
        let settings = Settings::defaults();
        for name in ["Lea", "Gorrim", "Torvik"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        for seat in [LEA, GORRIM, TORVIK] {
            world
                .research
                .realms
                .entry(seat)
                .or_default()
                .done
                .insert(crate::research::Tech::Communication3);
        }
        order(
            &mut world,
            &settings,
            0,
            Order::Found {
                player: LEA,
                name: "Eisenbund".to_owned(),
                sigil: "EIS".to_owned(),
                doctrine: Doctrine::Schwurbund,
            },
        )
        .unwrap();
        for seat in [GORRIM, TORVIK] {
            order(
                &mut world,
                &settings,
                0,
                Order::Join {
                    player: seat,
                    guild: GuildId(1),
                },
            )
            .unwrap();
        }
        (world, settings)
    }

    fn order(world: &mut World, settings: &Settings, moment: i64, order: Order) -> Result<Vec<crate::Event>, Refusal> {
        world.apply(settings, GameMs(moment), &Command::Guild(order))
    }

    fn eisenbund(world: &World) -> &Guild {
        &world.guilds[&GuildId(1)]
    }

    fn member(world: &World, seat: PlayerId) -> &Member {
        &eisenbund(world).members[&seat]
    }

    fn mine(world: &mut World, seat: PlayerId, adamant: i64) {
        let capital = world.players[&seat].capital.unwrap();
        let planet = world.universe.planets.get_mut(&capital).unwrap();
        planet.facilities.insert(Facility::AdamantDrill, 1);
        planet.facilities.insert(Facility::SunCathedral, 1);
        planet.stock.insert(Good::Adamant, adamant);
    }

    #[test]
    fn a_guild_is_founded_once_with_a_free_name() {
        let (mut world, settings) = guild();
        let guild = eisenbund(&world);
        assert_eq!(guild.doctrine, Doctrine::Schwurbund);
        assert_eq!(guild.levy, Fee::Income);
        assert!(guild.rule(Rule::Help).holds);
        assert_eq!(guild.rule(Rule::Help).consequence, Consequence::Demotion);
        assert!(guild.leads(LEA));
        assert!(!guild.leads(GORRIM));
        assert_eq!(
            member(&world, GORRIM).standing,
            value(&settings, Param::GuildsStandingStart)
        );
        assert_eq!(guild_of(&world, TORVIK), Some(GuildId(1)));
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Join {
                    player: LEA,
                    guild: GuildId(1)
                }
            ),
            Err(Refusal::NotAllowed("Du bist schon in einer Gilde"))
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Found {
                    player: LEA,
                    name: "Zweite".to_owned(),
                    sigil: "ZW".to_owned(),
                    doctrine: Doctrine::Hanse,
                }
            ),
            Err(Refusal::NotAllowed("Du bist schon in einer Gilde"))
        );
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Join {
                    name: "Ostara".to_owned(),
                },
            )
            .unwrap();
        crate::research::teach(&mut world, PlayerId(4), crate::research::Tech::Communication3);
        for (name, sigil) in [("Eisenbund", "NEU"), ("Neu", "EIS"), (" ", "NEU"), ("Neu", "ZUVIELE")] {
            assert_eq!(
                order(
                    &mut world,
                    &settings,
                    0,
                    Order::Found {
                        player: PlayerId(4),
                        name: name.to_owned(),
                        sigil: sigil.to_owned(),
                        doctrine: Doctrine::Hanse,
                    }
                ),
                Err(Refusal::BadName),
                "{name} {sigil}"
            );
        }
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Found {
                    player: PlayerId(9),
                    name: "Geist".to_owned(),
                    sigil: "GST".to_owned(),
                    doctrine: Doctrine::Hanse,
                }
            ),
            Err(Refusal::UnknownPlayer)
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Join {
                    player: PlayerId(9),
                    guild: GuildId(1)
                }
            ),
            Err(Refusal::UnknownPlayer)
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Join {
                    player: PlayerId(4),
                    guild: GuildId(7)
                }
            ),
            Err(Refusal::NotAllowed("Diese Gilde gibt es nicht"))
        );
        let events = order(
            &mut world,
            &settings,
            0,
            Order::Found {
                player: PlayerId(4),
                name: "Hanse".to_owned(),
                sigil: "HAN".to_owned(),
                doctrine: Doctrine::Hanse,
            },
        )
        .unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Guild(Happened::Founded {
                player: PlayerId(4),
                guild: GuildId(2),
                name: "Hanse".to_owned(),
            })
        );
    }

    #[test]
    fn the_leader_passes_on_and_the_last_one_closes_the_guild() {
        let (mut world, settings) = guild();
        world
            .guilds
            .get_mut(&GuildId(1))
            .unwrap()
            .members
            .get_mut(&TORVIK)
            .unwrap()
            .standing += 1;
        order(&mut world, &settings, 0, Order::Leave { player: LEA }).unwrap();
        assert!(eisenbund(&world).leads(TORVIK), "the highest standing leads");
        assert!(!eisenbund(&world).leads(GORRIM));
        order(&mut world, &settings, 0, Order::Leave { player: GORRIM }).unwrap();
        assert!(eisenbund(&world).leads(TORVIK));
        order(&mut world, &settings, 0, Order::Leave { player: TORVIK }).unwrap();
        assert!(world.guilds.is_empty());
        assert_eq!(
            order(&mut world, &settings, 0, Order::Leave { player: TORVIK }),
            Err(Refusal::NotAllowed("Du bist in keiner Gilde"))
        );
    }

    #[test]
    fn on_equal_standing_the_first_seat_leads() {
        let (mut world, settings) = guild();
        order(&mut world, &settings, 0, Order::Leave { player: LEA }).unwrap();
        assert!(eisenbund(&world).leads(GORRIM));
    }

    #[test]
    fn only_the_leadership_sets_the_politics() {
        let (mut world, settings) = guild();
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::SetFee {
                    player: GORRIM,
                    levy: Fee::Nothing
                }
            ),
            Err(Refusal::NotAllowed("Nur die Leitung entscheidet das"))
        );
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Join {
                    name: "Ostara".to_owned(),
                },
            )
            .unwrap();
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::SetFee {
                    player: PlayerId(4),
                    levy: Fee::Nothing
                }
            ),
            Err(Refusal::NotAllowed("Du bist in keiner Gilde"))
        );
        order(
            &mut world,
            &settings,
            0,
            Order::SetDoctrine {
                player: LEA,
                doctrine: Doctrine::Hanse,
            },
        )
        .unwrap();
        assert_eq!(eisenbund(&world).levy, Fee::Trades);
        assert!(!eisenbund(&world).rule(Rule::Help).holds);
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Neue Lehre: Hanse. Gewinn ist das höchste Gut."
        );
        order(
            &mut world,
            &settings,
            0,
            Order::SetRule {
                player: LEA,
                rule: Rule::Help,
                holds: true,
            },
        )
        .unwrap();
        assert!(eisenbund(&world).rule(Rule::Help).holds);
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Die Regel „Hilferufen folgen“ gilt jetzt."
        );
        order(
            &mut world,
            &settings,
            0,
            Order::SetRule {
                player: LEA,
                rule: Rule::Help,
                holds: false,
            },
        )
        .unwrap();
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Die Regel „Hilferufen folgen“ ist aufgehoben."
        );
        order(
            &mut world,
            &settings,
            0,
            Order::SetConsequence {
                player: LEA,
                rule: Rule::Report,
                consequence: Consequence::Expulsion,
            },
        )
        .unwrap();
        assert_eq!(eisenbund(&world).rule(Rule::Report).consequence, Consequence::Expulsion);
        assert!(!eisenbund(&world).rule(Rule::Report).holds);
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Wer „Angriffe melden“ bricht: Ausschluss."
        );
        let events = order(
            &mut world,
            &settings,
            0,
            Order::SetFee {
                player: LEA,
                levy: Fee::Income,
            },
        )
        .unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Guild(Happened::Politics {
                player: LEA,
                guild: GuildId(1),
                text: "Die Gildenabgabe ist jetzt: 1 % aller Einnahmen.".to_owned(),
            })
        );
        assert_eq!(eisenbund(&world).memory.len(), 5);
        assert_eq!(eisenbund(&world).memory[0].about, None);
    }

    #[test]
    fn the_memory_keeps_its_number_of_entries() {
        let (mut world, mut settings) = guild();
        settings.change(Param::GuildsLogEntries, 2, GameMs(0), false).unwrap();
        for holds in [true, false, true] {
            order(
                &mut world,
                &settings,
                0,
                Order::SetRule {
                    player: LEA,
                    rule: Rule::Fee,
                    holds,
                },
            )
            .unwrap();
        }
        assert_eq!(eisenbund(&world).memory.len(), 2);
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Die Regel „Gildenabgabe zahlen“ gilt jetzt."
        );
    }

    #[test]
    fn the_fee_is_announced_falls_due_and_can_be_paid_in_part() {
        let (mut world, settings) = guild();
        for seat in [LEA, GORRIM, TORVIK] {
            mine(&mut world, seat, 1_000_000);
        }
        let period = first_period(&settings, GameMs(0));
        assert_eq!(period, 0);
        let notice = announce_moment(&settings, period);
        let due_at = due_moment(&settings, period);
        let deadline = deadline_moment(&settings, period);
        assert_eq!(due_at, GameMs(value(&settings, Param::GuildsFeePeriodMs)));
        assert_eq!(notice, GameMs(due_at.0 - value(&settings, Param::GuildsFeeNoticeMs)));
        assert_eq!(deadline, GameMs(due_at.0 + value(&settings, Param::GuildsFeeWindowMs)));
        world.advance(&settings, GameMs(notice.0 - 1));
        assert!(member(&world, LEA).dues.is_empty());
        world.advance(&settings, notice);
        let expected = income(&world, &settings, notice, LEA) * value(&settings, Param::GuildsFeeIncomePermille) / 1000;
        assert!(expected > 0);
        assert_eq!(
            member(&world, LEA).dues[&0],
            Due {
                amount: expected,
                from: due_at,
                until: deadline,
                paid: None
            }
        );
        assert_eq!(eisenbund(&world).next_period, 1);
        assert_eq!(
            order(
                &mut world,
                &settings,
                notice.0,
                Order::Pay {
                    player: LEA,
                    share: Share::Full
                }
            ),
            Err(Refusal::NotAllowed("Gerade ist keine Abgabe fällig"))
        );
        assert_eq!(open_due(&world, GameMs(due_at.0 - 1), LEA), None);
        world.advance(&settings, due_at);
        assert_eq!(open_due(&world, due_at, LEA).map(|(period, _)| period), Some(0));
        let before = capital_adamant(&world, LEA);
        let events = order(
            &mut world,
            &settings,
            due_at.0,
            Order::Pay {
                player: LEA,
                share: Share::Full,
            },
        )
        .unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Guild(Happened::Paid {
                player: LEA,
                guild: GuildId(1),
                owed: expected,
                paid: expected,
            })
        );
        assert_eq!(capital_adamant(&world, LEA), before - expected);
        order(
            &mut world,
            &settings,
            due_at.0,
            Order::Pay {
                player: GORRIM,
                share: Share::Half,
            },
        )
        .unwrap();
        let half = expected * value(&settings, Param::GuildsHalfPermille) / 1000;
        assert_eq!(member(&world, GORRIM).dues[&0].paid, Some(half));
        assert_eq!(member(&world, GORRIM).short, expected - half);
        assert_eq!(
            member(&world, GORRIM).suspicion,
            value(&settings, Param::GuildsSuspicionHalf)
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                due_at.0,
                Order::Pay {
                    player: GORRIM,
                    share: Share::Full
                }
            ),
            Err(Refusal::NotAllowed("Gerade ist keine Abgabe fällig"))
        );
        world.advance(&settings, GameMs(deadline.0 - 1));
        assert_eq!(member(&world, TORVIK).dues[&0].paid, None);
        world.advance(&settings, deadline);
        assert_eq!(member(&world, TORVIK).dues[&0].paid, Some(0), "the deadline passed");
        assert!(member(&world, TORVIK).asked, "nothing is noticed at once");
        assert_eq!(member(&world, TORVIK).suspicion, 0);
        assert!(!member(&world, GORRIM).asked, "half is noticed later");
        assert_eq!(eisenbund(&world).treasury, expected + half);
        assert_eq!(eisenbund(&world).memory[0].about, Some(TORVIK));
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "In der Kasse fehlt ein Anteil. Die Gilde fragt im Funk nach. Eure Regel sieht vor: Verwarnung."
        );
        assert!(member(&world, LEA).suspicion == 0 && !member(&world, LEA).asked);
    }

    #[test]
    fn half_twice_is_noticed_and_full_clears_the_suspicion() {
        let (mut world, mut settings) = guild();
        settings
            .change(Param::GuildsLedgerPeriods, 1, GameMs(0), false)
            .unwrap();
        mine(&mut world, GORRIM, 10_000_000);
        mine(&mut world, TORVIK, 10_000_000);
        order(
            &mut world,
            &settings,
            0,
            Order::SetRule {
                player: LEA,
                rule: Rule::Fee,
                holds: false,
            },
        )
        .unwrap();
        for period in 0..2 {
            let due_at = due_moment(&settings, period);
            world.advance(&settings, due_at);
            order(
                &mut world,
                &settings,
                due_at.0,
                Order::Pay {
                    player: GORRIM,
                    share: Share::Half,
                },
            )
            .unwrap();
            order(
                &mut world,
                &settings,
                due_at.0,
                Order::Pay {
                    player: TORVIK,
                    share: Share::Full,
                },
            )
            .unwrap();
        }
        assert!(member(&world, GORRIM).asked);
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "In der Kasse fehlt ein Anteil. Die Gilde fragt im Funk nach."
        );
        assert_eq!(member(&world, TORVIK).suspicion, 0);
        assert_eq!(member(&world, GORRIM).dues.len(), 1, "the cash book keeps one period");
        assert!(member(&world, GORRIM).dues.contains_key(&1));
    }

    #[test]
    fn a_guild_without_fee_asks_nothing() {
        let (mut world, settings) = guild();
        mine(&mut world, LEA, 1_000_000);
        order(
            &mut world,
            &settings,
            0,
            Order::SetFee {
                player: LEA,
                levy: Fee::Nothing,
            },
        )
        .unwrap();
        world.advance(&settings, due_moment(&settings, 0));
        assert!(member(&world, LEA).dues.is_empty());
        order(
            &mut world,
            &settings,
            0,
            Order::SetFee {
                player: LEA,
                levy: Fee::Trades,
            },
        )
        .unwrap();
        world.advance(&settings, due_moment(&settings, 1));
        assert!(member(&world, LEA).dues.is_empty(), "no trade yet");
        assert_eq!(Fee::Nothing.permille(&settings, GameMs(0)), 0);
    }

    #[test]
    fn a_guild_founded_later_starts_with_the_next_announcement() {
        let mut world = World::default();
        let settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        crate::research::teach(&mut world, LEA, crate::research::Tech::Communication3);
        let late = GameMs(announce_moment(&settings, 0).0 + 1);
        assert_eq!(first_period(&settings, late), 1);
        assert_eq!(first_period(&settings, announce_moment(&settings, 0)), 0);
        world
            .apply(
                &settings,
                late,
                &Command::Guild(Order::Found {
                    player: LEA,
                    name: "Spät".to_owned(),
                    sigil: "SP".to_owned(),
                    doctrine: Doctrine::FreieSterne,
                }),
            )
            .unwrap();
        assert_eq!(eisenbund(&world).next_period, 1);
        assert_eq!(next_due(&world, &settings), Some(announce_moment(&settings, 1)));
    }

    fn asked(world: &mut World, settings: &Settings, seat: PlayerId, short: i64) {
        let found = world
            .guilds
            .get_mut(&GuildId(1))
            .unwrap()
            .members
            .get_mut(&seat)
            .unwrap();
        found.asked = true;
        found.short = short;
        let _ = settings;
    }

    #[test]
    fn the_member_asked_pays_explains_or_stays_silent() {
        let (mut world, settings) = guild();
        let start = value(&settings, Param::GuildsStandingStart);
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Reply {
                    player: GORRIM,
                    reply: Reply::Silence
                }
            ),
            Err(Refusal::NotAllowed("Niemand fragt dich gerade"))
        );
        mine(&mut world, GORRIM, 700);
        asked(&mut world, &settings, GORRIM, 500);
        order(
            &mut world,
            &settings,
            0,
            Order::Reply {
                player: GORRIM,
                reply: Reply::PayRest,
            },
        )
        .unwrap();
        assert_eq!(member(&world, GORRIM).short, 0);
        assert_eq!(capital_adamant(&world, GORRIM), 200);
        assert_eq!(eisenbund(&world).treasury, 500);
        assert_eq!(
            member(&world, GORRIM).standing,
            start + value(&settings, Param::GuildsPayRestStanding)
        );
        assert!(!member(&world, GORRIM).asked);
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Zahlt 500 Adamant nach. Damit ist es erledigt."
        );
        asked(&mut world, &settings, TORVIK, 500);
        order(
            &mut world,
            &settings,
            0,
            Order::Reply {
                player: TORVIK,
                reply: Reply::Explain,
            },
        )
        .unwrap();
        assert!(member(&world, TORVIK).excused);
        assert!(eisenbund(&world).flagged.is_empty());
        assert_eq!(
            member(&world, TORVIK).standing,
            start - value(&settings, Param::GuildsExplainStanding)
        );
        asked(&mut world, &settings, TORVIK, 500);
        order(
            &mut world,
            &settings,
            0,
            Order::Reply {
                player: TORVIK,
                reply: Reply::Explain,
            },
        )
        .unwrap();
        assert!(eisenbund(&world).flagged.contains(&TORVIK), "not believed twice");
        assert_eq!(
            member(&world, TORVIK).standing,
            start - value(&settings, Param::GuildsExplainStanding) - value(&settings, Param::GuildsSilenceStanding)
        );
        asked(&mut world, &settings, GORRIM, 0);
        let events = order(
            &mut world,
            &settings,
            0,
            Order::Reply {
                player: GORRIM,
                reply: Reply::Silence,
            },
        )
        .unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Guild(Happened::Replied {
                player: GORRIM,
                reply: Reply::Silence,
            })
        );
        assert!(eisenbund(&world).flagged.contains(&GORRIM));
        assert_eq!(
            member(&world, GORRIM).standing,
            start + value(&settings, Param::GuildsPayRestStanding) - value(&settings, Param::GuildsSilenceStanding)
        );
    }

    #[test]
    fn the_leadership_sanctions_by_hand() {
        let (mut world, settings) = guild();
        let start = value(&settings, Param::GuildsStandingStart);
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Sanction {
                    player: GORRIM,
                    member: TORVIK,
                    sanction: Sanction::LookAway,
                }
            ),
            Err(Refusal::NotAllowed("Nur die Leitung entscheidet das"))
        );
        for target in [LEA, PlayerId(9)] {
            assert_eq!(
                order(
                    &mut world,
                    &settings,
                    0,
                    Order::Sanction {
                        player: LEA,
                        member: target,
                        sanction: Sanction::LookAway,
                    }
                ),
                Err(Refusal::NotAllowed("Darüber entscheidest du nicht"))
            );
        }
        world.guilds.get_mut(&GuildId(1)).unwrap().flagged.insert(GORRIM);
        order(
            &mut world,
            &settings,
            0,
            Order::Sanction {
                player: LEA,
                member: GORRIM,
                sanction: Sanction::Apply(Consequence::Warning),
            },
        )
        .unwrap();
        assert!(eisenbund(&world).flagged.is_empty());
        assert_eq!(member(&world, GORRIM).sanctions, 1);
        assert_eq!(
            member(&world, GORRIM).standing,
            start - value(&settings, Param::GuildsWarningStanding)
        );
        mine(&mut world, TORVIK, 100_000);
        asked(&mut world, &settings, TORVIK, 4_000);
        world
            .guilds
            .get_mut(&GuildId(1))
            .unwrap()
            .members
            .get_mut(&TORVIK)
            .unwrap()
            .asked = false;
        order(
            &mut world,
            &settings,
            0,
            Order::Sanction {
                player: LEA,
                member: TORVIK,
                sanction: Sanction::Apply(Consequence::Fine),
            },
        )
        .unwrap();
        let fine = (4_000 * value(&settings, Param::GuildsFineFactor)).max(value(&settings, Param::GuildsFineMinimum));
        assert_eq!(capital_adamant(&world, TORVIK), 100_000 - fine);
        assert_eq!(eisenbund(&world).treasury, fine);
        assert_eq!(member(&world, TORVIK).short, 0);
        assert_eq!(
            eisenbund(&world).memory[0].text,
            format!("Zahlt {fine} Adamant Strafe.")
        );
        assert_eq!(
            member(&world, TORVIK).standing,
            start - value(&settings, Param::GuildsFineStanding)
        );
        order(
            &mut world,
            &settings,
            0,
            Order::Sanction {
                player: LEA,
                member: TORVIK,
                sanction: Sanction::Apply(Consequence::Demotion),
            },
        )
        .unwrap();
        assert_eq!(member(&world, TORVIK).rank, Rank::Candidate);
        assert_eq!(
            member(&world, TORVIK).standing,
            start - value(&settings, Param::GuildsFineStanding) - value(&settings, Param::GuildsDemotionStanding)
        );
        order(
            &mut world,
            &settings,
            0,
            Order::Sanction {
                player: LEA,
                member: TORVIK,
                sanction: Sanction::LookAway,
            },
        )
        .unwrap();
        assert_eq!(member(&world, TORVIK).sanctions, 2, "looking away is no sanction");
        assert_eq!(eisenbund(&world).memory[0].text, "Die Leitung lässt es ruhen.");
        let events = order(
            &mut world,
            &settings,
            0,
            Order::Sanction {
                player: LEA,
                member: TORVIK,
                sanction: Sanction::Apply(Consequence::Expulsion),
            },
        )
        .unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Guild(Happened::Sanctioned {
                player: LEA,
                member: TORVIK,
                sanction: Sanction::Apply(Consequence::Expulsion),
            })
        );
        assert!(!eisenbund(&world).members.contains_key(&TORVIK));
        assert_eq!(eisenbund(&world).memory[0].about, Some(TORVIK));
    }

    #[test]
    fn the_fine_has_a_minimum() {
        let (mut world, settings) = guild();
        mine(&mut world, GORRIM, 1_000_000);
        order(
            &mut world,
            &settings,
            0,
            Order::Sanction {
                player: LEA,
                member: GORRIM,
                sanction: Sanction::Apply(Consequence::Fine),
            },
        )
        .unwrap();
        assert_eq!(eisenbund(&world).treasury, value(&settings, Param::GuildsFineMinimum));
    }

    fn call(world: &mut World, settings: &Settings, caller: PlayerId) -> Result<Vec<crate::Event>, Refusal> {
        order(
            world,
            settings,
            0,
            Order::Call {
                player: caller,
                title: "Der Kaltmark-Konvoi".to_owned(),
                text: "Gorrim will einen Konvoi abfangen. Allein fehlen ihm die Jäger.".to_owned(),
                request: "40 Abfangjäger für zwei Tage".to_owned(),
                reward: "Beute nach Einsatz".to_owned(),
            },
        )
    }

    #[test]
    fn a_call_for_help_is_answered_once_by_each_other_member() {
        let (mut world, settings) = guild();
        let start = value(&settings, Param::GuildsStandingStart);
        let events = call(&mut world, &settings, GORRIM).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Guild(Happened::Called {
                player: GORRIM,
                call: 1,
                title: "Der Kaltmark-Konvoi".to_owned(),
            })
        );
        assert_eq!(
            eisenbund(&world).calls[0].until,
            GameMs(value(&settings, Param::GuildsCallMs))
        );
        call(&mut world, &settings, TORVIK).unwrap();
        assert_eq!(eisenbund(&world).calls[1].id, 2);
        let answer = |answer| Order::Answer {
            player: LEA,
            call: 1,
            answer,
        };
        assert_eq!(
            order(&mut world, &settings, 0, answer(Answer::ForPrice)),
            Err(Refusal::NotAllowed("Gegen Bezahlung hilft man nur in der Hanse"))
        );
        order(&mut world, &settings, 0, answer(Answer::Yes)).unwrap();
        assert_eq!(
            member(&world, LEA).standing,
            start + value(&settings, Param::GuildsCallYesSelf)
        );
        assert_eq!(
            member(&world, GORRIM).standing,
            start + value(&settings, Param::GuildsCallYesCaller)
        );
        assert_eq!(eisenbund(&world).memory[0].text, "Hilft bei „Der Kaltmark-Konvoi“.");
        assert_eq!(
            order(&mut world, &settings, 0, answer(Answer::No)),
            Err(Refusal::NotAllowed("Auf diesen Ruf kannst du nicht antworten"))
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Answer {
                    player: GORRIM,
                    call: 1,
                    answer: Answer::Yes
                }
            ),
            Err(Refusal::NotAllowed("Auf diesen Ruf kannst du nicht antworten"))
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Answer {
                    player: LEA,
                    call: 9,
                    answer: Answer::Yes
                }
            ),
            Err(Refusal::NotAllowed("Diesen Ruf gibt es nicht"))
        );
        order(
            &mut world,
            &settings,
            0,
            Order::Answer {
                player: TORVIK,
                call: 1,
                answer: Answer::No,
            },
        )
        .unwrap();
        assert_eq!(
            member(&world, TORVIK).standing,
            start - value(&settings, Param::GuildsCallNoRuleSelf)
        );
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Sagt bei „Der Kaltmark-Konvoi“ ab. Das bricht die Regel „Hilferufen folgen“."
        );
        let late = value(&settings, Param::GuildsCallMs);
        assert_eq!(
            order(
                &mut world,
                &settings,
                late,
                Order::Answer {
                    player: LEA,
                    call: 2,
                    answer: Answer::Yes
                }
            ),
            Err(Refusal::NotAllowed("Auf diesen Ruf kannst du nicht antworten"))
        );
    }

    #[test]
    fn in_the_hanse_help_has_a_price_and_no_rule_obliges() {
        let (mut world, settings) = guild();
        let start = value(&settings, Param::GuildsStandingStart);
        order(
            &mut world,
            &settings,
            0,
            Order::SetDoctrine {
                player: LEA,
                doctrine: Doctrine::Hanse,
            },
        )
        .unwrap();
        call(&mut world, &settings, GORRIM).unwrap();
        order(
            &mut world,
            &settings,
            0,
            Order::Answer {
                player: LEA,
                call: 1,
                answer: Answer::ForPrice,
            },
        )
        .unwrap();
        assert_eq!(
            member(&world, LEA).standing,
            start + value(&settings, Param::GuildsCallPriceSelf)
        );
        assert_eq!(
            eisenbund(&world).memory[0].text,
            "Hilft bei „Der Kaltmark-Konvoi“ gegen Bezahlung."
        );
        order(
            &mut world,
            &settings,
            0,
            Order::Answer {
                player: TORVIK,
                call: 1,
                answer: Answer::No,
            },
        )
        .unwrap();
        assert_eq!(
            member(&world, TORVIK).standing,
            start - value(&settings, Param::GuildsCallNoSelf)
        );
        assert_eq!(eisenbund(&world).memory[0].text, "Sagt bei „Der Kaltmark-Konvoi“ ab.");
        assert_eq!(
            member(&world, GORRIM).standing,
            start + value(&settings, Param::GuildsCallPriceCaller) - value(&settings, Param::GuildsCallNoCaller)
        );
    }

    #[test]
    fn a_call_needs_a_guild_and_texts() {
        let (mut world, settings) = guild();
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Join {
                    name: "Ostara".to_owned(),
                },
            )
            .unwrap();
        assert_eq!(
            call(&mut world, &settings, PlayerId(4)),
            Err(Refusal::NotAllowed("Du bist in keiner Gilde"))
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Call {
                    player: LEA,
                    title: String::new(),
                    text: "x".to_owned(),
                    request: "x".to_owned(),
                    reward: "x".to_owned(),
                }
            ),
            Err(Refusal::BadName)
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Answer {
                    player: PlayerId(4),
                    call: 1,
                    answer: Answer::Yes
                }
            ),
            Err(Refusal::NotAllowed("Du bist in keiner Gilde"))
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Pay {
                    player: PlayerId(4),
                    share: Share::Full
                }
            ),
            Err(Refusal::NotAllowed("Du bist in keiner Gilde"))
        );
        assert_eq!(
            order(
                &mut world,
                &settings,
                0,
                Order::Reply {
                    player: PlayerId(4),
                    reply: Reply::Explain
                }
            ),
            Err(Refusal::NotAllowed("Du bist in keiner Gilde"))
        );
    }

    #[test]
    fn standing_stays_in_its_range() {
        let (mut world, settings) = guild();
        let most = value(&settings, Param::GuildsStandingMax);
        raise_standing(&mut world, &settings, GameMs(0), LEA, most * 2);
        assert_eq!(member(&world, LEA).standing, most);
        raise_standing(&mut world, &settings, GameMs(0), LEA, -most * 2);
        assert_eq!(member(&world, LEA).standing, 0);
        raise_standing(&mut world, &settings, GameMs(0), PlayerId(9), 1);
    }

    #[test]
    fn codes_and_labels() {
        for doctrine in Doctrine::ALL {
            assert_eq!(Doctrine::from_code(doctrine.code()), Some(*doctrine));
            assert!(!doctrine.motto().is_empty() && !doctrine.text().is_empty() && !doctrine.label().is_empty());
            assert_eq!(doctrine.rules().len(), Rule::ALL.len());
            assert!(doctrine.text().ends_with('.'), "a sentence: {}", doctrine.text());
        }
        for rule in Rule::ALL {
            assert!(rule.text().ends_with('.'), "a sentence: {}", rule.text());
        }
        assert_eq!(Doctrine::FreieSterne.levy(), Fee::Nothing);
        assert_eq!(
            Doctrine::Hanse.rules()[&Rule::Undercut].consequence,
            Consequence::Expulsion
        );
        assert!(!Doctrine::FreieSterne.rules().values().any(|setting| setting.holds));
        for rule in Rule::ALL {
            assert_eq!(Rule::from_code(rule.code()), Some(*rule));
            assert_ne!(rule.text(), "");
        }
        for consequence in Consequence::ALL {
            assert_eq!(Consequence::from_code(consequence.code()), Some(*consequence));
        }
        assert_eq!(Consequence::Warning.next(), Consequence::Fine);
        assert_eq!(Consequence::Expulsion.next(), Consequence::Warning);
        for levy in Fee::ALL {
            assert_eq!(Fee::from_code(levy.code()), Some(*levy));
        }
        for share in [Share::Full, Share::Half, Share::Nothing] {
            assert_eq!(Share::from_code(share.code()), Some(share));
        }
        assert_eq!(Share::from_code("x"), None);
        let settings = Settings::defaults();
        assert_eq!(Fee::Trades.label(&settings, GameMs(0)), "10 % aller Tauschgeschäfte");
        assert_eq!(Fee::Nothing.label(&settings, GameMs(0)), "Keine Abgabe");
        assert_eq!(percent(10), "1");
        assert_eq!(percent(5), "0,5");
        assert_eq!(percent(125), "12,5");
        assert_eq!(Share::Nothing.portion(80, &settings, GameMs(0)), 0);
        assert_eq!(Share::Full.portion(80, &settings, GameMs(0)), 80);
        assert_eq!(Consequence::Fine.label(), "Strafzahlung");
        assert_eq!(Doctrine::Schwurbund.label(), "Schwurbund");
    }

    #[test]
    fn coverage_is_the_adamant_of_the_capital() {
        let (mut world, _) = guild();
        mine(&mut world, LEA, 500);
        assert!(covered(&world, LEA, 500));
        assert!(!covered(&world, LEA, 501));
    }

    /// The refusal of a guild before Kommunikation 3 (first hours, stage
    /// „Erster Kontakt“, E/v3-first-hours/3).
    const NO_CONTACT: &str = "Gilden öffnen sich erst mit Kommunikation 3";

    fn learn(world: &mut World, seat: PlayerId, techs: &[crate::research::Tech]) {
        world
            .research
            .realms
            .entry(seat)
            .or_default()
            .done
            .extend(techs.iter().copied());
    }

    /// Lea, Gorrim and Torvik in a round without any guild and without
    /// research.
    fn newcomers() -> (World, Settings) {
        let mut world = World::default();
        let settings = Settings::defaults();
        for name in ["Lea", "Gorrim", "Torvik"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        (world, settings)
    }

    fn found(seat: PlayerId, name: &str, sigil: &str) -> Order {
        Order::Found {
            player: seat,
            name: name.to_owned(),
            sigil: sigil.to_owned(),
            doctrine: Doctrine::Hanse,
        }
    }

    #[test]
    fn without_communication_three_no_guild_is_founded() {
        use crate::research::Tech;
        let (mut world, settings) = newcomers();
        assert_eq!(
            order(&mut world, &settings, 0, found(LEA, "Eisenbund", "EIS")),
            Err(Refusal::NotAllowed(NO_CONTACT))
        );
        learn(&mut world, LEA, &[Tech::Communication1, Tech::Communication2]);
        assert_eq!(
            order(&mut world, &settings, 0, found(LEA, "Eisenbund", "EIS")),
            Err(Refusal::NotAllowed(NO_CONTACT)),
            "the first flight and the satellites are not enough"
        );
        assert!(world.guilds.is_empty());
        learn(&mut world, LEA, &[Tech::Communication3]);
        assert!(order(&mut world, &settings, 0, found(LEA, "Eisenbund", "EIS")).is_ok());
        assert_eq!(guild_of(&world, LEA), Some(GuildId(1)));
    }

    #[test]
    fn without_communication_three_no_guild_is_joined() {
        use crate::research::Tech;
        let (mut world, settings) = newcomers();
        learn(
            &mut world,
            LEA,
            &[Tech::Communication1, Tech::Communication2, Tech::Communication3],
        );
        order(&mut world, &settings, 0, found(LEA, "Eisenbund", "EIS")).unwrap();
        let join = |seat| Order::Join {
            player: seat,
            guild: GuildId(1),
        };
        assert_eq!(
            order(&mut world, &settings, 0, join(GORRIM)),
            Err(Refusal::NotAllowed(NO_CONTACT))
        );
        learn(&mut world, GORRIM, &[Tech::Communication1, Tech::Communication2]);
        assert_eq!(
            order(&mut world, &settings, 0, join(GORRIM)),
            Err(Refusal::NotAllowed(NO_CONTACT)),
            "the first flight and the satellites are not enough"
        );
        assert_eq!(guild_of(&world, GORRIM), None);
        learn(&mut world, GORRIM, &[Tech::Communication3]);
        assert!(order(&mut world, &settings, 0, join(GORRIM)).is_ok());
        assert_eq!(guild_of(&world, GORRIM), Some(GuildId(1)));
        assert_eq!(guild_of(&world, TORVIK), None);
    }
}
