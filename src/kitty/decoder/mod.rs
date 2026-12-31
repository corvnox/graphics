// SPDX-License-Identifier: GPL-3.0-or-later

//! Stateful kitty graphics decoder with bounded chunk accumulation.

mod commands;
mod continuation;
mod deliver;
mod pending;
mod state;

pub use state::KittyDecoder;
