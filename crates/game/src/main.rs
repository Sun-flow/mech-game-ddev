//! The game program `mech-game` (SPECS.md section 5).

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code, reason = "the modules are filled in step by step")]

mod cli;
mod clock;
mod core;
mod display;
mod input;
mod keys;
mod logsink;
mod name;
mod random;
mod scene;
mod startup;
mod tools;
mod transport;
mod worker;

fn main() {}
