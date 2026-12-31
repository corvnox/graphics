// SPDX-License-Identifier: GPL-3.0-or-later

//! Delete selector store fixture builder.

use super::encoding::rgba;
use super::protocol::kitty;
use corvnox_graphics::{GraphicsStore, Limits};

pub(super) fn delete_fixture() -> GraphicsStore {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let one = rgba(1, 0, 0, 255);
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=1,p=101,c=2,r=2,z=5",
        &one,
        0,
        0,
    );
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=2,p=102,c=2,r=2,z=-1",
        &one,
        2,
        2,
    );
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=3,p=103,c=1,r=1,z=5",
        &one,
        5,
        0,
    );
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=4,p=104,c=1,r=1,z=0",
        &one,
        0,
        5,
    );
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=5,p=105,c=1,r=1,z=0",
        &one,
        6,
        6,
    );
    kitty(&mut store, "a=f,i=5,f=32,s=1,v=1,z=10", &one, 0, 0);
    store
}
