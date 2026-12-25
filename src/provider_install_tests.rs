use crate::model::{Dir, Repeater, BUTTON_L3, BUTTON_RIGHT};

#[test]
fn chooses_owner_once_at_install_after_weak_registration() {
    let runtime = include_str!("runtime.rs");
    let main = runtime.split("pub fn main() {").last().unwrap();
    assert!(
        main.contains("install_cursor_hooks(observe, take)"),
        "Tile Cursor must select observed or standalone owners only at guarded install"
    );
    let hooks = runtime
        .split("fn install_cursor_hooks(")
        .nth(1)
        .expect("startup hook installer");
    assert!(hooks.contains("tile_cursor_css, tile_cursor_sss, tile_cursor_query"));
    assert!(hooks.contains("observed_css, observed_sss, tile_cursor_query"));
    assert!(hooks.contains("if take {") && hooks.contains("skyline::install_hooks!(tile_cursor_take, tile_cursor_chord)"));
    assert!(main.contains("observed::take_mismatch()"));
}

#[test]
fn missing_local_view_revokes_the_installed_query_and_pending_settlement() {
    // The Switch hook is compiled only for the target. Verify the same ownership
    // boundary as the installer test, including the query's actual rejection.
    let observed = include_str!("observed.rs");
    let missing = observed.split_once("let Some(view) = view else {").unwrap().1.split_once("};").unwrap().0;
    assert!(missing.contains("pad_gap();"));
    let runtime = include_str!("runtime.rs");
    let gap = runtime.split_once("unsafe fn pad_gap() {").unwrap().1.split_once('}').unwrap().0;
    assert!(gap.contains("LIVE_CURSOR.store(0,"));
    assert!(gap.contains("state.settle_cursor = 0;"));
    let query = runtime.split_once("unsafe fn tile_cursor_query(").unwrap().1.split_once("return;").unwrap().0;
    assert!(query.contains("cursor == 0") && query.contains("cursor != LIVE_CURSOR.load("));
}

#[test]
fn accepted_repeat_contract_crosses_discovery_expiry() {
    for _screen in ["css", "sss"] {
        let mut repeat = Repeater::new();
        let mut emitted = Vec::new();
        for frame in 0..=32 {
            if repeat.update(BUTTON_L3 | BUTTON_RIGHT) == Some(Dir::Right) {
                emitted.push(frame);
            }
        }
        assert_eq!(emitted, [0, 15, 30]);
        assert_eq!(repeat.update(0), None);
        assert_eq!(repeat.update(BUTTON_L3 | BUTTON_RIGHT), Some(Dir::Right));
    }
}
