//! Nova Polis on Laravel for Rust: the shell around the rules of `polis-core`
//! (okf/architecture/system.md). The rules never depend on this crate.
#![allow(missing_docs, reason = "the macros of Laravel for Rust generate undocumented items")]

mod app;
pub mod auth;
pub mod config;
mod console;
pub mod events;
pub mod game;
pub mod http;
pub mod listeners;
pub mod mail;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
