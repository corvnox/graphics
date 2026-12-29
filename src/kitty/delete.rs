// SPDX-License-Identifier: GPL-3.0-or-later

//! Delete selector decoding for `a=d`.

use super::control::Control;
use super::replies::CommandResult;
use super::types::{KittyAction, KittyDelete};

/// Processes `a=d`.
pub(super) fn delete(control: &Control) -> CommandResult {
    let selector = control.delete.unwrap_or(b'a');
    let has_cell_keys = control.has_x || control.has_y;
    let deletion = match selector {
        b'a' => KittyDelete::AllPlacements,
        b'A' => KittyDelete::All,
        b'i' | b'I' => match (control.image_id, control.placement_id) {
            (Some(_), Some(placement)) => KittyDelete::Placement(placement),
            (Some(image), None) => KittyDelete::Image(image),
            _ => KittyDelete::Ignore,
        },
        b'p' | b'P' => match control.placement_id {
            // Legacy placement-id selector kept for compatibility when `p`
            // is present; with only coordinates it follows the spec cell form.
            Some(placement) => KittyDelete::Placement(placement),
            None if has_cell_keys => KittyDelete::Cell {
                row: control.y.saturating_sub(1),
                col: control.x.saturating_sub(1),
                z: None,
            },
            None => KittyDelete::Ignore,
        },
        b'c' | b'C' => KittyDelete::Cursor,
        b'q' | b'Q' if control.has_x && control.has_y => KittyDelete::Cell {
            row: control.y.saturating_sub(1),
            col: control.x.saturating_sub(1),
            z: Some(control.z),
        },
        b'r' | b'R' if control.has_x && control.has_y => {
            let start = u32::try_from(control.x).unwrap_or(0);
            let end = u32::try_from(control.y).unwrap_or(0);
            if control.x < 0 || control.y < 0 || start > end {
                KittyDelete::Ignore
            } else {
                KittyDelete::Range { start, end }
            }
        }
        b'f' | b'F' => match control.image_id {
            Some(image) => KittyDelete::Frames(image),
            None => KittyDelete::Ignore,
        },
        b'x' | b'X' if control.has_x => KittyDelete::Column(control.x.saturating_sub(1)),
        b'y' | b'Y' if control.has_y => KittyDelete::Row(control.y.saturating_sub(1)),
        _ => KittyDelete::Ignore,
    };
    let changed = !matches!(deletion, KittyDelete::Ignore);
    CommandResult {
        action: Some(KittyAction::Delete(deletion)),
        reply: None,
        changed,
    }
}
