//! The rules of Nova Polis.
//!
//! Pure and deterministic: no clock, no randomness, no IO of its own. The
//! server and the simulation hand in the game time, the settings and the seed;
//! the same commands in the same order give the same events on every machine
//! (okf/architecture/system.md, „Determinism“).

pub mod chart;
pub mod clock;
pub mod contacts;
pub mod director;
pub mod economy;
pub mod fleets;
pub mod friends;
pub mod gates;
pub mod ground;
pub mod guilds;
pub mod houses;
pub mod influence;
pub mod intel;
pub mod ledger;
pub mod missions;
pub mod monuments;
pub mod ordal;
pub mod outside;
pub mod politics;
pub mod republic;
pub mod research;
pub mod rewind;
pub mod rng;
pub mod stages;
pub mod system;
pub mod trade;
pub mod universe;
pub mod void;
pub mod world;

pub use economy::{Building, HomeWorld};
pub use polis_config::{GameMs, Param, Settings};
pub use system::System;
pub use universe::{Facility, Good, Place, Planet, SystemRef, Universe};
pub use world::{Act, Command, Event, EventKind, PlayerId, Refusal, World};
