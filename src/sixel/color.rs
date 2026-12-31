// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel color register selection and definition.

use super::constants::{Color, MAX_COLOR_REGISTERS};
use super::numbers::{expect_semicolon, read_component, read_required};
use super::state::Decoder;
use crate::error::GraphicsError;

impl Decoder<'_> {
    /// Parses a color introducer: `#Pc` or `#Pc;2;r;g;b`.
    pub(super) fn parse_color(&mut self, pos: &mut usize) -> Result<(), GraphicsError> {
        let register = read_required(self.bytes, pos, "sixel color index missing")?;
        let register = usize::try_from(register)
            .ok()
            .filter(|&index| index < MAX_COLOR_REGISTERS)
            .ok_or_else(|| GraphicsError::new("sixel color register out of range"))?;

        if self.bytes.get(*pos) == Some(&b';') {
            *pos += 1;
            let space = read_required(self.bytes, pos, "sixel color space missing")?;
            expect_semicolon(self.bytes, pos)?;
            if space != 2 {
                return Err(GraphicsError::new(
                    "unsupported sixel color coordinate system",
                ));
            }
            let r = read_component(self.bytes, pos)?;
            expect_semicolon(self.bytes, pos)?;
            let g = read_component(self.bytes, pos)?;
            expect_semicolon(self.bytes, pos)?;
            let b = read_component(self.bytes, pos)?;
            if self.bytes.get(*pos) == Some(&b';') {
                return Err(GraphicsError::new("too many sixel color parameters"));
            }
            self.registers[register] = Color { r, g, b };
        }

        self.current = register;
        Ok(())
    }
}
