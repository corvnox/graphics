// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel raster attribute parsing.

use super::numbers::{expect_semicolon, read_required};
use super::state::Decoder;
use crate::error::GraphicsError;

impl Decoder<'_> {
    /// Parses raster attributes: `"Pan;Pad;Ph;Pv`.
    pub(super) fn parse_raster(&mut self, pos: &mut usize) -> Result<(), GraphicsError> {
        let _pan = read_required(self.bytes, pos, "sixel raster pan missing")?;
        expect_semicolon(self.bytes, pos)?;
        let _pad = read_required(self.bytes, pos, "sixel raster pad missing")?;
        expect_semicolon(self.bytes, pos)?;
        let ph = u64::from(read_required(
            self.bytes,
            pos,
            "sixel raster width missing",
        )?);
        expect_semicolon(self.bytes, pos)?;
        let pv = u64::from(read_required(
            self.bytes,
            pos,
            "sixel raster height missing",
        )?);
        if self.bytes.get(*pos) == Some(&b';') {
            return Err(GraphicsError::new("too many sixel raster parameters"));
        }
        if ph > self.max_dimension || pv > self.max_dimension {
            return Err(GraphicsError::new(
                "sixel raster dimensions exceed maximum dimension",
            ));
        }

        self.declared_width = ph;
        self.declared_height = pv;
        Ok(())
    }
}
