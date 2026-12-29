// SPDX-License-Identifier: GPL-3.0-or-later

//! Application of decoded kitty actions to the graphics store.

use alloc::vec::Vec;

use super::geometry::{cells_for, meta_from_options};
use super::placements::PlacementFailure;
use super::replies::{is_error_reply, kitty_error_from_reply, replace_ok_reply};
use super::state::GraphicsStore;
use super::types::{GraphicsOutcome, PlacementMeta, PlacementSpec};
use crate::error::GraphicsError;
use crate::kitty::{KittyAction, KittyPlacement, KittyPlacementOptions};

impl GraphicsStore {
    /// Routes and applies a kitty graphics payload.
    pub(super) fn handle_kitty(&mut self, payload: &[u8], row: u32, col: u32) -> GraphicsOutcome {
        let limits = self.limits;
        let cell_width = self.cell_width;
        let cell_height = self.cell_height;
        let kitty_outcome = self.kitty.handle(payload, &limits, cell_width, cell_height);

        let mut replies = kitty_outcome.replies;
        let mut changed = false;
        if let Some(reply) = replies.iter().find(|reply| is_error_reply(reply)) {
            self.last_error = Some(kitty_error_from_reply(reply));
        }
        let options = kitty_outcome.options;
        for action in kitty_outcome.actions {
            match action {
                KittyAction::Transmit {
                    id,
                    image,
                    placement,
                } => {
                    changed |=
                        self.apply_transmit(id, image, placement, options, row, col, &mut replies);
                }
                KittyAction::Place {
                    image_id,
                    placement,
                } => {
                    changed |=
                        self.apply_place(image_id, placement, options, row, col, &mut replies);
                }
                KittyAction::Delete(deletion) => {
                    if self.apply_delete(deletion, row, col) {
                        changed = true;
                    }
                }
                KittyAction::Query { .. } => {}
                KittyAction::Frame { image_id, frame } => {
                    if let Err(failure) = self.apply_frame(image_id, frame) {
                        replace_ok_reply(
                            &mut replies,
                            image_id,
                            failure.code,
                            failure.error.message(),
                        );
                        self.last_error = Some(failure.error);
                    } else {
                        changed = true;
                    }
                }
                KittyAction::ControlAnimation { image_id, control } => {
                    if let Err(failure) = self.apply_control_animation(image_id, control) {
                        replace_ok_reply(
                            &mut replies,
                            image_id,
                            failure.code,
                            failure.error.message(),
                        );
                        self.last_error = Some(failure.error);
                    } else {
                        changed = true;
                    }
                }
                KittyAction::Compose { image_id, compose } => {
                    if let Err(failure) = self.apply_compose(image_id, compose) {
                        replace_ok_reply(
                            &mut replies,
                            image_id,
                            failure.code,
                            failure.error.message(),
                        );
                        self.last_error = Some(failure.error);
                    } else {
                        changed = true;
                    }
                }
            }
        }

        let changed = changed || !replies.is_empty();
        GraphicsOutcome { changed, replies }
    }

    /// Stores a transmitted image and optional placement (`a=t`/`a=T`).
    #[allow(clippy::too_many_arguments)]
    fn apply_transmit(
        &mut self,
        id: Option<u32>,
        image: crate::types::RgbaImage,
        placement: Option<KittyPlacement>,
        options: KittyPlacementOptions,
        row: u32,
        col: u32,
        replies: &mut [Vec<u8>],
    ) -> bool {
        let width = image.width;
        let height = image.height;
        let image_id = match self.store_image(id, image) {
            Ok(image_id) => image_id,
            Err(error) => {
                let error_id = id.unwrap_or(0);
                replace_ok_reply(replies, error_id, "ENOSPC", error.message());
                self.last_error = Some(error);
                return false;
            }
        };
        if let Some(placement) = placement {
            let meta = match placement_meta(&placement, options) {
                Ok(meta) => meta,
                Err(failure) => {
                    replace_ok_reply(
                        replies,
                        id.unwrap_or(image_id),
                        failure.code,
                        failure.error.message(),
                    );
                    self.last_error = Some(failure.error);
                    return true;
                }
            };
            let cols = placement
                .cols
                .unwrap_or_else(|| cells_for(width, self.cell_width));
            let rows = placement
                .rows
                .unwrap_or_else(|| cells_for(height, self.cell_height));
            let result = self.add_placement(PlacementSpec {
                id: placement.id,
                image_id,
                row,
                col,
                rows,
                cols,
                x_offset: placement.x_pixel,
                y_offset: placement.y_pixel,
                z: placement.z,
                meta,
            });
            if let Err(failure) = result {
                let error_id = id.unwrap_or(image_id);
                replace_ok_reply(replies, error_id, failure.code, failure.error.message());
                self.last_error = Some(failure.error);
            }
        }
        true
    }

    /// Places a previously transmitted image (`a=p`).
    #[allow(clippy::too_many_arguments)]
    fn apply_place(
        &mut self,
        image_id: u32,
        placement: KittyPlacement,
        options: KittyPlacementOptions,
        row: u32,
        col: u32,
        replies: &mut [Vec<u8>],
    ) -> bool {
        let Some((width, height)) = self.touch_and_dimensions(image_id) else {
            let error = GraphicsError::new("kitty image not found");
            replace_ok_reply(replies, image_id, "ENOENT", error.message());
            self.last_error = Some(error);
            return false;
        };
        let meta = match placement_meta(&placement, options) {
            Ok(meta) => meta,
            Err(failure) => {
                replace_ok_reply(replies, image_id, failure.code, failure.error.message());
                self.last_error = Some(failure.error);
                return false;
            }
        };
        let cols = placement
            .cols
            .unwrap_or_else(|| cells_for(width, self.cell_width));
        let rows = placement
            .rows
            .unwrap_or_else(|| cells_for(height, self.cell_height));
        let result = self.add_placement(PlacementSpec {
            id: placement.id,
            image_id,
            row,
            col,
            rows,
            cols,
            x_offset: placement.x_pixel,
            y_offset: placement.y_pixel,
            z: placement.z,
            meta,
        });
        match result {
            Ok(()) => true,
            Err(failure) => {
                replace_ok_reply(replies, image_id, failure.code, failure.error.message());
                self.last_error = Some(failure.error);
                false
            }
        }
    }
}

/// Builds placement metadata, rejecting a partial relative parent reference.
fn placement_meta(
    placement: &KittyPlacement,
    options: KittyPlacementOptions,
) -> Result<PlacementMeta, PlacementFailure> {
    if options.parent_image.is_some() != options.parent_placement.is_some() {
        return Err(PlacementFailure {
            code: "ENOPARENT",
            error: GraphicsError::new("parent placement not found"),
        });
    }
    Ok(meta_from_options(options, placement.x, placement.y))
}
