//! Console commands and the schedule.

pub mod leader;
pub mod serve;
pub mod start;

use laravel::schedule::{self, Schedule};

use crate::game::account_watch;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(account_watch::sweep)
        .name("account-watch")
        .hourly()
        .on_one_runner();
}
