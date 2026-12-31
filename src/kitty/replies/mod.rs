// SPDX-License-Identifier: GPL-3.0-or-later

//! Protocol failure values, framed replies and command dispatch.

mod dispatch;
mod framing;
mod result;

pub(super) use dispatch::process_command;
pub(super) use framing::error_outcome;
pub(super) use result::{CommandResult, Failure};
