// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty relative placements, placeholders, delete selectors and media tests.

use corvnox_graphics::{
    AnimationLimits, GraphicsOutcome, GraphicsPayload, GraphicsStore, KittyAction, KittyDecoder,
    KittyDelete, Limits,
};

const ESC_G: &[u8] = b"\x1b_G";

fn encode_base64(data: &[u8]) -> Vec<u8> {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = Vec::new();
    for chunk in data.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        output.push(TABLE[usize::from(first >> 2)]);
        output.push(TABLE[usize::from(((first & 0x03) << 4) | (second >> 4))]);
        if chunk.len() > 1 {
            output.push(TABLE[usize::from(((second & 0x0F) << 2) | (third >> 6))]);
        } else {
            output.push(b'=');
        }
        if chunk.len() > 2 {
            output.push(TABLE[usize::from(third & 0x3F)]);
        } else {
            output.push(b'=');
        }
    }
    output
}

fn kitty(
    store: &mut GraphicsStore,
    control: &str,
    data: &[u8],
    row: u32,
    col: u32,
) -> GraphicsOutcome {
    let mut payload = control.as_bytes().to_vec();
    payload.push(b';');
    payload.extend_from_slice(&encode_base64(data));
    store.handle(GraphicsPayload::Kitty {
        payload: &payload,
        row,
        col,
    })
}

fn kitty_raw(store: &mut GraphicsStore, payload: &[u8], row: u32, col: u32) -> GraphicsOutcome {
    store.handle(GraphicsPayload::Kitty { payload, row, col })
}

fn decoder_raw(decoder: &mut KittyDecoder, payload: &[u8]) -> corvnox_graphics::KittyOutcome {
    decoder.handle(payload, &Limits::default(), 1, 1)
}

fn reply_text(reply: &[u8]) -> String {
    String::from_utf8_lossy(reply).into_owned()
}

fn has_reply(outcome: &GraphicsOutcome, needle: &str) -> bool {
    outcome
        .replies
        .iter()
        .any(|reply| reply_text(reply).contains(needle))
}

fn has_decoder_reply(outcome: &corvnox_graphics::KittyOutcome, needle: &str) -> bool {
    outcome
        .replies
        .iter()
        .any(|reply| reply_text(reply).contains(needle))
}

fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Vec<u8> {
    vec![red, green, blue, alpha]
}

fn placement_ids(store: &GraphicsStore) -> Vec<u32> {
    store
        .placements()
        .iter()
        .map(|placement| placement.id)
        .collect()
}

#[test]
fn decodes_relative_placeholder_cursor_and_source_metadata() {
    let mut decoder = KittyDecoder::new();

    let outcome = decoder_raw(
        &mut decoder,
        b"a=p,i=5,p=9,P=5,Q=4,H=2,V=-1,C=1,w=64,h=32,x=3,y=4",
    );
    assert!(outcome.changed);
    assert!(outcome.options.no_cursor_move);
    assert!(!outcome.options.unicode_placeholder);
    assert_eq!(outcome.options.parent_image, Some(5));
    assert_eq!(outcome.options.parent_placement, Some(4));
    assert_eq!(outcome.options.h_offset, 2);
    assert_eq!(outcome.options.v_offset, -1);
    assert_eq!(outcome.options.source_width, 64);
    assert_eq!(outcome.options.source_height, 32);
    match &outcome.actions[0] {
        KittyAction::Place {
            image_id,
            placement,
        } => {
            assert_eq!(*image_id, 5);
            assert_eq!(placement.id, Some(9));
            assert_eq!((placement.x, placement.y), (3, 4));
        }
        other => panic!("unexpected action: {other:?}"),
    }

    let outcome = decoder_raw(&mut decoder, b"a=p,i=5,p=10,c=3,r=2,U=1,w=10,h=20");
    assert!(outcome.options.unicode_placeholder);
    assert!(!outcome.options.no_cursor_move);
    assert_eq!(outcome.options.parent_image, None);
    assert_eq!(outcome.options.parent_placement, None);
    assert_eq!(outcome.options.source_width, 10);
    assert_eq!(outcome.options.source_height, 20);
    assert!(has_decoder_reply(&outcome, "OK"));

    // Virtual placements cannot be relative.
    let outcome = decoder_raw(&mut decoder, b"a=p,i=5,p=11,P=5,Q=9,U=1");
    assert!(outcome.actions.is_empty());
    assert!(has_decoder_reply(&outcome, "EINVAL"));

    // Animation control grammar.
    let outcome = decoder_raw(&mut decoder, b"a=a,i=3,c=7,s=3,r=2,z=48,v=4");
    assert!(has_decoder_reply(&outcome, "OK"));
    match &outcome.actions[0] {
        KittyAction::ControlAnimation { image_id, control } => {
            assert_eq!(*image_id, 3);
            assert_eq!(control.state, Some(3));
            assert_eq!(control.frame, Some(2));
            assert_eq!(control.gap_ms, Some(48));
            assert_eq!(control.current_frame, Some(7));
            assert_eq!(control.loops, Some(4));
        }
        other => panic!("unexpected action: {other:?}"),
    }
    let outcome = decoder_raw(&mut decoder, b"a=a,i=3,z=10");
    assert!(outcome.actions.is_empty());
    assert!(has_decoder_reply(&outcome, "EINVAL"));
    let outcome = decoder_raw(&mut decoder, b"a=a,i=3,s=0");
    assert!(has_decoder_reply(&outcome, "OK"));

    // Compose grammar.
    let outcome = decoder_raw(
        &mut decoder,
        b"a=c,i=1,r=7,c=9,w=23,h=27,X=4,Y=8,x=1,y=3,C=1",
    );
    assert!(has_decoder_reply(&outcome, "OK"));
    match &outcome.actions[0] {
        KittyAction::Compose { image_id, compose } => {
            assert_eq!(*image_id, 1);
            assert_eq!(compose.source_frame, Some(7));
            assert_eq!(compose.dest_frame, Some(9));
            assert_eq!(compose.width, Some(23));
            assert_eq!(compose.height, Some(27));
            assert_eq!((compose.source_x, compose.source_y), (4, 8));
            assert_eq!((compose.x, compose.y), (1, 3));
            assert!(compose.overwrite);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}

#[test]
fn relative_placements_follow_parents_scroll_and_cascade() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let pixel = [1, 2, 3, 255];
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=10,p=5,c=2,r=2",
        &pixel,
        2,
        3,
    );
    let out = kitty(&mut store, "a=p,i=10,p=6,P=10,Q=5,H=2,V=1", &[], 0, 0);
    assert!(has_reply(&out, "OK"));
    assert_eq!(store.image_count(), 1);
    let placements = store.placements();
    assert_eq!(placements.len(), 2);
    let parent = placements.iter().find(|p| p.id == 5).unwrap();
    assert_eq!((parent.row, parent.col), (2, 3));
    let child = placements.iter().find(|p| p.id == 6).unwrap();
    assert_eq!((child.row, child.col), (3, 5));
    let meta = store.placement_meta(6).expect("child metadata");
    assert_eq!(meta.parent, Some((10, 5)));
    assert_eq!((meta.h_offset, meta.v_offset), (2, 1));

    // Create image 11 and make a grandchild placement relative to id 6.
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=11", &[4, 5, 6, 255], 0, 0);
    let out = kitty(&mut store, "a=p,i=11,p=7,P=10,Q=6,H=-1,V=2", &[], 9, 9);
    assert!(has_reply(&out, "OK"));
    let grandchild = store
        .placements()
        .iter()
        .find(|p| p.id == 7)
        .copied()
        .expect("grandchild");
    assert_eq!(
        (grandchild.image_id, grandchild.row, grandchild.col),
        (11, 5, 4)
    );
    assert_eq!(store.placement_meta(7).unwrap().parent, Some((10, 6)));

    // Scrolling shifts parents and children together.
    assert!(store.scroll(-1));
    let row_of = |store: &GraphicsStore, id: u32| {
        store
            .placements()
            .iter()
            .find(|p| p.id == id)
            .map(|p| (p.row, p.col))
            .unwrap()
    };
    assert_eq!(row_of(&store, 5), (1, 3));
    assert_eq!(row_of(&store, 6), (2, 5));
    assert_eq!(row_of(&store, 7), (4, 4));

    // Deleting the parent cascades through children and metadata.
    let out = kitty(&mut store, "a=d,d=p,p=5", &[], 0, 0);
    assert!(out.changed);
    assert!(store.placements().is_empty());
    assert!(store.placement_meta(5).is_none());
    assert!(store.placement_meta(6).is_none());
    assert!(store.placement_meta(7).is_none());
    assert_eq!(store.image_count(), 2);
}

#[test]
fn relative_placement_errors_parent_cycle_and_depth() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=10,p=5,c=1,r=1",
        &rgba(1, 2, 3, 255),
        1,
        1,
    );
    let out = kitty(&mut store, "a=p,i=10,p=6,P=10,Q=5,H=1", &[], 0, 0);
    assert!(has_reply(&out, "OK"));
    assert_eq!(placement_ids(&store), vec![5, 6]);

    // Missing or partial parents are rejected with ENOPARENT.
    for control in [
        "a=p,i=10,p=20,P=10,Q=999",
        "a=p,i=10,p=21,P=10",
        "a=p,i=10,p=22,Q=5",
    ] {
        let out = kitty(&mut store, control, &[], 0, 0);
        assert!(has_reply(&out, "ENOPARENT"), "control {control}");
        assert!(store.last_error().is_some());
    }
    assert_eq!(placement_ids(&store), vec![5, 6]);

    // Replacing a placement so it becomes a descendant of itself is a cycle.
    let out = kitty(&mut store, "a=p,i=10,p=5,P=10,Q=6", &[], 0, 0);
    assert!(has_reply(&out, "ECYCLE"));
    assert_eq!(placement_ids(&store), vec![5, 6]);
    let parent = store
        .placements()
        .iter()
        .find(|p| p.id == 5)
        .copied()
        .unwrap();
    assert_eq!((parent.row, parent.col), (1, 1));

    // Chain depth limit reports ETOODEEP.
    store.set_animation_limits(AnimationLimits {
        max_relative_depth: 2,
        ..AnimationLimits::default()
    });
    let out = kitty(&mut store, "a=p,i=10,p=7,P=10,Q=6,V=1", &[], 0, 0);
    assert!(has_reply(&out, "OK"));
    let out = kitty(&mut store, "a=p,i=10,p=8,P=10,Q=7,V=1", &[], 0, 0);
    assert!(has_reply(&out, "ETOODEEP"));
    assert_eq!(placement_ids(&store), vec![5, 6, 7]);

    // Relative placement never uses the cursor coordinates.
    let child = store
        .placements()
        .iter()
        .find(|p| p.id == 7)
        .copied()
        .unwrap();
    assert_eq!((child.row, child.col), (2, 2));
}

#[test]
fn placeholder_cursor_policy_and_source_metadata_are_stored() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let out = kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=20,p=30,c=3,r=2,U=1,C=1,x=2,y=3,w=10,h=20,X=4,Y=5",
        &rgba(10, 20, 30, 255),
        1,
        2,
    );
    assert!(has_reply(&out, "OK"));
    let placement = store.placements()[0];
    assert_eq!(
        (
            placement.id,
            placement.image_id,
            placement.row,
            placement.col
        ),
        (30, 20, 1, 2)
    );
    assert_eq!((placement.cols, placement.rows), (3, 2));
    assert_eq!((placement.x_offset, placement.y_offset), (4, 5));
    let meta = store.placement_meta(30).expect("placeholder metadata");
    assert!(meta.unicode_placeholder);
    assert!(meta.no_cursor_move);
    assert_eq!(meta.parent, None);
    assert_eq!((meta.source_x, meta.source_y), (2, 3));
    assert_eq!((meta.source_width, meta.source_height), (10, 20));

    // Plain placements store default metadata.
    let out = kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=21,p=31,c=1,r=1",
        &rgba(1, 1, 1, 255),
        0,
        0,
    );
    assert!(has_reply(&out, "OK"));
    assert_eq!(store.placement_meta(31), Some(Default::default()));

    // clear drops placement metadata as well.
    store.clear();
    assert!(store.placement_meta(30).is_none());
}

fn delete_fixture() -> GraphicsStore {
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

#[test]
fn delete_selectors_cover_cells_cursor_columns_rows_ranges_and_frames() {
    // Cell selector uses 1-based x/y per the kitty spec.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=p,x=6,y=1", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![101, 102, 103, 105]);
    let out = kitty(&mut store, "a=d,d=p,x=99,y=99", &[], 0, 0);
    assert!(!out.changed);
    assert_eq!(placement_ids(&store), vec![101, 102, 103, 105]);

    // Cursor selector uses the payload cursor cell.
    let out = kitty_raw(&mut store, b"a=d,d=c", 2, 2);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![101, 103, 105]);
    let out = kitty_raw(&mut store, b"a=d,d=c", 50, 50);
    assert!(!out.changed);

    // Cell + z selector.
    let out = kitty(&mut store, "a=d,d=q,x=1,y=1,z=5", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![103, 105]);
    let out = kitty(&mut store, "a=d,d=q,x=1,y=1,z=-1", &[], 0, 0);
    assert!(!out.changed);

    // Column selector removes placements intersecting the column.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=x,x=1", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![102, 104, 105]);

    // Row selector removes placements intersecting the row.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=y,y=1", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![102, 103, 105]);

    // Image id range selector removes images and their placements.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=r,x=2,y=4", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![101, 105]);
    assert_eq!(store.image_count(), 2);
    assert!(store.image(2).is_none());
    assert!(store.image(4).is_none());
    let out = kitty(&mut store, "a=d,d=r,x=9,y=2", &[], 0, 0);
    assert!(!out.changed);

    // Animation frame deletion keeps the root image and its placements.
    let mut store = delete_fixture();
    assert_eq!(store.animation_frame_count(5), Some(2));
    assert_eq!(store.total_animation_bytes(), 4);
    let out = kitty(&mut store, "a=d,d=f,i=5", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(store.animation_frame_count(5), Some(1));
    assert_eq!(store.total_animation_bytes(), 0);
    assert_eq!(store.current_frame_number(5), Some(1));
    assert!(store.image(5).is_some());
    assert!(placement_ids(&store).contains(&105));
    let out = kitty(&mut store, "a=d,d=f,i=5", &[], 0, 0);
    assert!(!out.changed);

    // Legacy placement-id selector and existing selectors remain intact.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=p,p=103", &[], 0, 0);
    assert!(out.changed);
    assert!(!placement_ids(&store).contains(&103));
    let out = kitty(&mut store, "a=d,d=p,p=103", &[], 0, 0);
    assert!(!out.changed);
    let out = kitty(&mut store, "a=d,d=A", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert!(!kitty(&mut store, "a=d,d=A", &[], 0, 0).changed);
}

#[test]
fn decode_delete_selector_actions() {
    let mut decoder = KittyDecoder::new();
    let cases: &[(&[u8], KittyDelete)] = &[
        (
            b"a=d,d=p,x=2,y=3",
            KittyDelete::Cell {
                row: 2,
                col: 1,
                z: None,
            },
        ),
        (b"a=d,d=c", KittyDelete::Cursor),
        (
            b"a=d,d=q,x=2,y=3,z=-1",
            KittyDelete::Cell {
                row: 2,
                col: 1,
                z: Some(-1),
            },
        ),
        (b"a=d,d=x,x=5", KittyDelete::Column(4)),
        (b"a=d,d=y,y=6", KittyDelete::Row(5)),
        (b"a=d,d=r,x=2,y=9", KittyDelete::Range { start: 2, end: 9 }),
        (b"a=d,d=f,i=3", KittyDelete::Frames(3)),
    ];
    for (payload, expected) in cases {
        let outcome = decoder_raw(&mut decoder, payload);
        assert_eq!(outcome.actions, vec![KittyAction::Delete(*expected)]);
        assert!(outcome.changed, "payload {payload:?}");
        assert!(outcome.replies.is_empty());
    }
    // Unsupported/back-compat selector remains ignored.
    let outcome = decoder_raw(&mut decoder, b"a=d,d=z,z=-1");
    assert_eq!(
        outcome.actions,
        vec![KittyAction::Delete(KittyDelete::Ignore)]
    );
    assert!(!outcome.changed);
}

#[test]
fn file_temp_and_shared_memory_media_are_rejected() {
    let mut decoder = KittyDecoder::new();
    let cases: &[&[u8]] = &[
        b"a=t,i=8,t=f;L2V0Yy9wYXNzd2Q=",
        b"a=T,f=100,i=9,t=t;AAAA",
        b"a=t,f=32,s=1,v=1,i=10,t=s;AAAA",
        b"a=f,i=11,f=32,s=1,v=1,t=f;AAAA",
        b"a=q,i=12,t=s",
        b"a=q,i=13,t=t",
    ];
    for payload in cases {
        let outcome = decoder_raw(&mut decoder, payload);
        assert!(outcome.actions.is_empty(), "payload {payload:?}");
        assert!(!outcome.changed, "payload {payload:?}");
        assert!(
            has_decoder_reply(&outcome, "EBADF"),
            "expected EBADF for {:?}: {:?}",
            String::from_utf8_lossy(payload),
            outcome
                .replies
                .iter()
                .map(|reply| reply_text(reply))
                .collect::<Vec<_>>()
        );
        assert!(outcome.replies[0].starts_with(ESC_G));
    }

    // Direct queries without data still succeed.
    let outcome = decoder_raw(&mut decoder, b"a=q,i=14,t=d");
    assert!(has_decoder_reply(&outcome, "OK"));

    // The store performs no image/placement mutation for rejected media.
    let mut store = GraphicsStore::new(Limits::default());
    for payload in cases {
        let outcome = kitty_raw(&mut store, payload, 0, 0);
        assert!(has_reply(&outcome, "EBADF"));
        assert!(store.last_error().is_some());
        assert_eq!(store.image_count(), 0);
        assert_eq!(store.placement_count(), 0);
    }
}
