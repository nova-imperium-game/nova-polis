//! Console commands and the schedule.

pub mod leader;
pub mod serve;
pub mod start;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(_schedule: &mut Schedule) {}
