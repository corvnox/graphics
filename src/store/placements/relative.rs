// SPDX-License-Identifier: GPL-3.0-or-later

//! Relative placement anchor resolution and cycle/depth validation.

use super::super::state::GraphicsStore;
use super::super::types::PlacementSpec;
use super::failure::PlacementFailure;

impl GraphicsStore {
    pub(super) fn relative_anchor(
        &self,
        spec: &PlacementSpec,
        id: u32,
        parent: (u32, u32),
    ) -> Result<(i32, i32), PlacementFailure> {
        let parent_placement = self
            .placements
            .iter()
            .find(|placement| placement.image_id == parent.0 && placement.id == parent.1)
            .copied()
            .ok_or_else(|| PlacementFailure::new("ENOPARENT", "parent placement not found"))?;
        let new_pair = (spec.image_id, id);
        let mut current = parent;
        let mut depth = 0usize;
        loop {
            if current == new_pair {
                return Err(PlacementFailure::new("ECYCLE", "relative placement cycle"));
            }
            let Some(placement) = self
                .placements
                .iter()
                .find(|placement| placement.image_id == current.0 && placement.id == current.1)
            else {
                return Err(PlacementFailure::new(
                    "ENOPARENT",
                    "parent placement not found",
                ));
            };
            depth += 1;
            if depth > self.animation_limits.max_relative_depth {
                return Err(PlacementFailure::new(
                    "ETOODEEP",
                    "relative placement chain too deep",
                ));
            }
            match self
                .placement_meta
                .get(&placement.id)
                .and_then(|meta| meta.parent)
            {
                Some(next) => current = next,
                None => break,
            }
        }
        Ok((
            parent_placement.row.saturating_add(spec.meta.v_offset),
            parent_placement.col.saturating_add(spec.meta.h_offset),
        ))
    }
}
