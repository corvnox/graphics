// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG chunk stream parsing and ordered chunk dispatch.

use super::bytes::error;
use super::chunk::read_chunk;
use super::header::parse_ihdr;
use super::plte;
use super::state::DecodeState;
use super::trns;
use crate::error::GraphicsError;
use crate::types::Limits;

const SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

pub(super) fn parse_chunks(input: &[u8], limits: &Limits) -> Result<DecodeState, GraphicsError> {
    let mut pos = SIGNATURE.len();
    let mut saw_chunk = false;
    let mut state = DecodeState::new();

    while pos < input.len() {
        let chunk = read_chunk(input, pos, &mut saw_chunk)?;
        let data = chunk.data;
        pos = chunk.next;

        if state.seen_idat && chunk.kind != *b"IDAT" {
            state.idat_closed = true;
        }

        if chunk.kind == *b"IHDR" {
            if state.header.is_some() {
                return Err(error("duplicate PNG IHDR chunk"));
            }
            state.header = Some(parse_ihdr(data, limits)?);
        } else if chunk.kind == *b"PLTE" {
            plte::apply(data, &mut state)?;
        } else if chunk.kind == *b"tRNS" {
            trns::apply(data, &mut state)?;
        } else if chunk.kind == *b"IDAT" {
            apply_idat(data, &mut state)?;
        } else if chunk.kind == *b"IEND" {
            if !data.is_empty() {
                return Err(error("PNG IEND chunk must be empty"));
            }
            if !state.seen_idat {
                return Err(error("PNG is missing IDAT chunks"));
            }
            state.seen_iend = true;
            break;
        } else if chunk.kind[0].is_ascii_uppercase() {
            return Err(error("unknown critical PNG chunk"));
        }
    }

    validate_end(input, pos, &state)?;
    Ok(state)
}

fn apply_idat(data: &[u8], state: &mut DecodeState) -> Result<(), GraphicsError> {
    if state.idat_closed {
        return Err(error("PNG IDAT chunks must be consecutive"));
    }
    let current = state
        .header
        .as_ref()
        .ok_or_else(|| error("PNG chunk appears before IHDR"))?;
    if !state.seen_idat && current.color_type == 3 && state.palette.is_none() {
        return Err(error("PNG indexed image requires PLTE before IDAT"));
    }
    state
        .idat
        .try_reserve(data.len())
        .map_err(|_| error("PNG image data allocation failed"))?;
    state.idat.extend_from_slice(data);
    state.seen_idat = true;
    Ok(())
}

fn validate_end(input: &[u8], pos: usize, state: &DecodeState) -> Result<(), GraphicsError> {
    if !state.seen_iend {
        return Err(error("PNG is missing IEND chunk"));
    }
    if pos != input.len() {
        return Err(error("trailing data after PNG IEND chunk"));
    }
    let header = state
        .header
        .as_ref()
        .ok_or_else(|| error("PNG is missing IHDR chunk"))?;
    if header.color_type == 3 && state.palette.is_none() {
        return Err(error("PNG indexed image is missing PLTE chunk"));
    }
    if !state.seen_idat {
        return Err(error("PNG is missing IDAT chunks"));
    }
    Ok(())
}
