// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-action kitty store dispatch.

use alloc::vec::Vec;

use super::super::animation::AnimationFailure;
use super::super::replies::replace_ok_reply;
use super::super::state::GraphicsStore;
use crate::kitty::{KittyAction, KittyPlacementOptions};

impl GraphicsStore {
    pub(super) fn apply_action(
        &mut self,
        action: KittyAction,
        options: KittyPlacementOptions,
        row: u32,
        col: u32,
        replies: &mut [Vec<u8>],
    ) -> bool {
        match action {
            KittyAction::Transmit {
                id,
                image,
                placement,
            } => self.apply_transmit(id, image, placement, options, row, col, replies),
            KittyAction::Place {
                image_id,
                placement,
            } => self.apply_place(image_id, placement, options, row, col, replies),
            KittyAction::Delete(deletion) => self.apply_delete(deletion, row, col),
            KittyAction::Query { .. } => false,
            KittyAction::Frame { image_id, frame } => {
                let result = self.apply_frame(image_id, frame);
                self.animation_result(result, image_id, replies)
            }
            KittyAction::ControlAnimation { image_id, control } => {
                let result = self.apply_control_animation(image_id, control);
                self.animation_result(result, image_id, replies)
            }
            KittyAction::Compose { image_id, compose } => {
                let result = self.apply_compose(image_id, compose);
                self.animation_result(result, image_id, replies)
            }
        }
    }

    fn animation_result(
        &mut self,
        result: Result<(), AnimationFailure>,
        image_id: u32,
        replies: &mut [Vec<u8>],
    ) -> bool {
        if let Err(failure) = result {
            replace_ok_reply(replies, image_id, failure.code, failure.error.message());
            self.last_error = Some(failure.error);
            false
        } else {
            true
        }
    }
}
