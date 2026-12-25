//! Stock r3 captures from process 81 and the single native Training hand.
//! Source sequence 545 = Training; 737 = Battlefield; 1001 = wrong tile;
//! 1180 = Battlefield with the first nonnormal form selected.
use crate::model::{neighbour, pack_step, Dir, Rect, Screen};
use crate::provider::Step;
use crate::stage::{actor_code_matches, qualified_panel, qualified_stage, start_move, Preview, Stage, StageFacts};

const TRAINING: &[u8; 120] = include_bytes!("stage_fixtures/preview-0-0.bin");
const BATTLEFIELD: &[u8; 120] = include_bytes!("stage_fixtures/preview-1-0.bin");
const SMALL: &[u8; 120] = include_bytes!("stage_fixtures/preview-2-0.bin");
const NON_NORMAL: &[u8; 120] = include_bytes!("stage_fixtures/preview-1-1.bin");

fn facts(bytes: &[u8; 120], panel: i32, kind: u64) -> StageFacts {
    let records = std::array::from_fn(|i| {
        let row = &bytes[i * 40..][..40];
        Preview {
            kind: u64::from_le_bytes(row[..8].try_into().unwrap()),
            form: i32::from_le_bytes(row[8..12].try_into().unwrap()),
            panel: i32::from_le_bytes(row[24..28].try_into().unwrap()),
        }
    });
    StageFacts { layout: crate::layout::Layout::Sss, tab: 0, slot: 0, getter: panel, actor_hover: panel, grid_kind: kind, records }
}

#[test]
fn release_hover_code_includes_the_final_ten_words() {
    let mut code = *include_bytes!("stage_fixtures/hover-actor.bin");
    assert!(actor_code_matches(&code));
    assert!(!actor_code_matches(&code[..296]));
    code[335] ^= 1;
    assert!(!actor_code_matches(&code));
}

#[test]
fn one_local_normal_preview_agrees_with_its_active_actor_and_grid() {
    assert_eq!(qualified_stage(facts(TRAINING, 0, 0x69006d116b904091)), Some(Stage::Training));
    let bf = facts(BATTLEFIELD, 1, 0x690004154b5c4392);
    assert_eq!(qualified_stage(bf), Some(Stage::Battlefield));
    assert_eq!(qualified_stage(facts(SMALL, 2, 0x690088171954c00c)), Some(Stage::SmallBattlefield));
    assert_eq!(qualified_stage(facts(NON_NORMAL, 1, bf.grid_kind)), None);

    for bad in [
        StageFacts { tab: 1, ..bf },
        StageFacts { slot: 1, ..bf },
        StageFacts { actor_hover: 2, ..bf },
        StageFacts { getter: 2, ..bf },
        StageFacts { grid_kind: 0x690088171954c00c, ..bf },
        StageFacts { records: [bf.records[0]; 3], ..bf },
    ] {
        assert_eq!(qualified_stage(bad), None);
    }
}

#[test]
fn stage_move_follows_the_next_applied_ack_from_qualified_rest() {
    // Stock panels 0 through 4 and clamp from the pinned Training layout.
    let row = [-294.0, -182.0, -70.0, 42.0, 154.0].map(|xmin| Rect {
        xmin,
        xmax: xmin + 112.0,
        ymin: 351.0,
        ymax: 437.0,
    });
    let bounds = Rect { xmin: -940.0, xmax: 940.0, ymin: -500.0, ymax: 540.0 };
    let actual = neighbour(&row[..], row[2].centre(), Dir::Right, &bounds);
    assert_eq!((actual.from, actual.to), (Some(2), Some(3)));
    let mut step = Step { ack: 2, applied: 2, ..Step::default() };
    step.emitted(pack_step(Screen::Sss, Dir::Right, &actual, None).0);
    let rest = (2, 2, 2);
    assert_eq!(start_move(rest, 2, step), Some((2, 3, 2, 3)));
    assert_eq!(start_move(rest, 3, step), None);
    assert_eq!(start_move((2, 1, 2), 2, step), None);
    assert_eq!(start_move((2, 2, 1), 2, step), None);
    assert_eq!(start_move(rest, 2, Step { last_written: 2, ..step }), None);
    assert_eq!(start_move(rest, 2, Step { to: None, ..step }), None);
    assert_eq!(start_move(rest, 2, Step { dir: None, ..step }), None);

    let actual = neighbour(&row[..], row[3].centre(), Dir::Right, &bounds);
    assert_eq!((actual.from, actual.to), (Some(3), Some(4)));
    step.emitted(pack_step(Screen::Sss, Dir::Right, &actual, None).0);
    assert_eq!(start_move((2, 3, 3), 2, step), Some((2, 4, 3, 4)));
}

#[test]
fn native_normal_preview_supports_the_route_through_final_destination() {
    // These fixture inputs combine the Normal single-player slot shape with the
    // typed panel values from the pinned stock vector and identity databases.
    for (panel, kind, id, name) in [
        (3, 0x69000517945ccdf9, 2, "Big Battlefield"),
        (4, 0x6900060c40bf5050, 3, "Final Destination"),
    ] {
        let mut facts = facts(TRAINING, panel, kind);
        facts.records[0] = Preview { kind, panel, form: 0 };
        let identity = qualified_stage(facts).map(|stage| (stage.id(), stage.name()));
        assert_eq!(identity, Some((Some(id), name)), "stock panel {panel}");
        assert_eq!(qualified_stage(StageFacts { actor_hover: 2, ..facts }), None);
        assert_eq!(qualified_stage(StageFacts { grid_kind: kind ^ 1, ..facts }), None);
        // Agreement among arbitrary fields cannot forge an exact stock identity.
        facts.grid_kind ^= 1;
        facts.records[0].kind ^= 1;
        assert_eq!(qualified_stage(facts), None);
        assert_eq!(qualified_panel(facts).map(|k| k.get()), Some(facts.grid_kind));
    }
}

// Yoga's Ordinary Smash owner at main+0x1b29dc0, with a same-frame getter at
// main+0x1b3304c. All twelve captures agree on clamp, ordered vector and preview.
const ORDINARY: &[u8; 16 + 118 * 24] = include_bytes!("stage_fixtures/ordinary-sss.bin");
const ORDINARY_PREVIEW: &[u8; 120] = include_bytes!("stage_fixtures/ordinary-preview.bin");
const ORDINARY_RB: &[u8; 120] = include_bytes!("stage_fixtures/ordinary-preview-rb.bin");
const ORDINARY_RO: &[u8; 120] = include_bytes!("stage_fixtures/ordinary-preview-ro.bin");
const ORDINARY_BF: &[u8; 120] = include_bytes!("stage_fixtures/ordinary-preview-bf.bin");

fn ordinary_layout(bytes: &[u8], count: usize) -> Option<crate::layout::Layout> {
    let word = |i: usize| u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
    crate::layout::Layout::identify(Screen::Sss, count, [word(0), word(8)], |i| {
        let offset = 16 + i * 24;
        ([word(offset), 0], [word(offset + 8), word(offset + 16)])
    })
}

#[test]
fn ordinary_stock_grid_is_distinct_and_checks_every_row_and_clamp() {
    let name = ordinary_layout(ORDINARY, 118).map(|x| x.name());
    assert_eq!(name, Some("sss.5008a63ffaa7de18"));
    assert_eq!(ordinary_layout(ORDINARY, 116), None);
    for offset in [0, 16, ORDINARY.len() - 1] {
        let mut changed = *ORDINARY;
        changed[offset] ^= 1;
        assert_eq!(ordinary_layout(&changed, 118), None);
    }
    assert_eq!(facts(ORDINARY_PREVIEW, 0, 0).records[0].kind, 0x690001166fbc7641);
}

#[test]
fn ordinary_random_form_controls_qualify_with_their_native_preview() {
    use crate::layout::Layout;

    let layout = ordinary_layout(ORDINARY, 118).unwrap();
    let kind = |panel: usize| {
        let offset = 16 + panel * 24;
        u64::from_le_bytes(ORDINARY[offset..offset + 8].try_into().unwrap())
    };
    let mut rb = facts(ORDINARY_RB, 1, kind(1));
    let mut ro = facts(ORDINARY_RO, 2, kind(2));
    let mut bf = facts(ORDINARY_BF, 3, kind(3));
    let mut normal = facts(ORDINARY_PREVIEW, 0, kind(0));
    rb.layout = layout;
    ro.layout = layout;
    bf.layout = layout;
    normal.layout = layout;
    assert_eq!(qualified_stage(rb), Some(Stage::RandomBattlefield));
    assert_eq!(qualified_stage(ro), Some(Stage::RandomOmega));
    assert_eq!(qualified_stage(bf), Some(Stage::Battlefield));

    let with_form = |mut stage: StageFacts, form| {
        stage.records[0].form = form;
        stage
    };
    for bad in [
        with_form(rb, 0),
        with_form(rb, 2),
        with_form(ro, 1),
        with_form(ro, 0),
        with_form(bf, 1),
        with_form(normal, 1),
        StageFacts { layout: Layout::Sss, ..rb },
        StageFacts { actor_hover: 2, ..rb },
        StageFacts { getter: 2, ..rb },
        StageFacts { grid_kind: rb.grid_kind ^ 1, ..rb },
        StageFacts { records: [rb.records[0]; 3], ..rb },
    ] {
        assert_eq!(qualified_stage(bad), None);
    }
}

#[test]
fn reader_preview_form_is_scoped_to_native_ordinary_random_controls() {
    use crate::layout::Layout;

    let rb = 0x6900_021c_23e8_aab5;
    let ro = 0x6900_0313_bb95_239c;
    for (layout, panel, kind, form) in [
        (Layout::OrdinarySss, 1, rb, 1),
        (Layout::OrdinarySss, 2, ro, 2),
        (Layout::Sss, 1, rb, 0),
        (Layout::Sss, 2, ro, 0),
        (Layout::Css, 1, rb, 0),
        (Layout::OrdinarySss, 1, ro, 0),
        (Layout::OrdinarySss, 2, rb, 0),
        (Layout::OrdinarySss, 0, 0x6900_0116_6fbc_7641, 0),
        (Layout::OrdinarySss, 3, 0x6900_0415_4b5c_4392, 0),
        (Layout::Sss, 0, 0x6900_6d11_6b90_4091, 0),
    ] {
        assert_eq!(crate::stage::preview_form(layout, panel, kind), form);
    }
}

#[test]
fn ordinary_random_controls_and_normal_stages_follow_typed_right_steps() {
    use crate::provider::{P1Token, Publisher, Sample};

    let layout = ordinary_layout(ORDINARY, 118).unwrap();
    let rect = |bytes: &[u8]| {
        let [xmin, xmax, ymin, ymax] = std::array::from_fn(|i| {
            f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap())
        });
        Rect { xmin, xmax, ymin, ymax }
    };
    let bounds = rect(&ORDINARY[..16]);
    let rows = ORDINARY[16..].as_chunks::<24>().0;
    let rects: Vec<_> = rows.iter().map(|r| rect(&r[8..])).collect();
    let route = [
        ("Random Normal", None, "normal"),
        ("Random Battlefield", None, "normal"),
        ("Random Omega", None, "normal"),
        ("Battlefield", Some(0), "normal"),
        ("Small Battlefield", Some(347), "normal"),
        ("Big Battlefield", Some(2), "normal"),
        ("Final Destination", Some(3), "normal"),
    ];
    let mut point = (-189.0, 358.0);
    let mut step = Step::default();
    for (i, (name, id, form)) in route.into_iter().enumerate() {
        let panel = i as i32;
        let kind = u64::from_le_bytes(rows[i][..8].try_into().unwrap());
        let fixture = match i {
            1 => ORDINARY_RB,
            2 => ORDINARY_RO,
            3 => ORDINARY_BF,
            _ => ORDINARY_PREVIEW,
        };
        let mut actor = facts(fixture, panel, kind);
        actor.layout = layout;
        // Panels 4–6 are modeled; their previews were not captured.
        if i >= 4 {
            actor.records[0] = Preview { kind, panel, form: 0 };
        }
        let stage = qualified_stage(actor).unwrap();
        assert_eq!((stage.name(), stage.id()), (name, id));
        assert_eq!(qualified_stage(StageFacts { actor_hover: -1, ..actor }), None);
        assert_eq!(qualified_stage(StageFacts { layout: crate::layout::Layout::Sss, ..actor }), None);
        let sample = Sample {
            screen: Some(Screen::Sss), grid: Some(layout), resting: true,
            at: Some(i as u16), hover: Some(i as u16), stage: Some(stage),
            stage_kind: core::num::NonZeroU64::new(kind),
            local_seat: Some(0), own_token: P1Token::Held, hand_carried: Some(0),
            step, ..Sample::default()
        };
        Publisher::default().poll(0, Some(sample), |bytes| {
            let body = std::str::from_utf8(bytes).unwrap();
            for field in [
                format!("name={name}"),
                format!("kind={}", id.map_or("unknown".into(), |k| k.to_string())),
                format!("form={form}"),
                format!("focus=sss.grid.{}", if id.is_none() { "random" } else { "normal" }),
                "layout=sss.5008a63ffaa7de18".to_owned(),
                "settled=1".to_owned(),
            ] {
                assert!(body.lines().any(|line| line == field), "{field}: {body}");
            }
            true
        });
        if i < route.len() - 1 {
            let movement = neighbour(&rects[..], point, Dir::Right, &bounds);
            assert_eq!((movement.from, movement.to), (Some(i), Some(i + 1)));
            let rest = (1, step.ack, i as u16);
            step.emitted(pack_step(Screen::Sss, Dir::Right, &movement, None).0);
            assert_eq!(start_move(rest, 1, step), Some((1, step.ack, i as u16, i as u16 + 1)));
            point = movement.target;
        }
    }
}

#[test]
fn stock_stage_matches_every_qualified_stock_panel() {
    use crate::layout::Layout;
    use crate::stage::stock_stage;

    for (layout, panel, kind, form, stage) in [
        (Layout::OrdinarySss, 0, 0x6900_0116_6fbc_7641, 0, Stage::RandomNormal),
        (Layout::OrdinarySss, 1, 0x6900_021c_23e8_aab5, 1, Stage::RandomBattlefield),
        (Layout::OrdinarySss, 2, 0x6900_0313_bb95_239c, 2, Stage::RandomOmega),
        (Layout::OrdinarySss, 3, 0x6900_0415_4b5c_4392, 0, Stage::Battlefield),
        (Layout::OrdinarySss, 4, 0x6900_8817_1954_c00c, 0, Stage::SmallBattlefield),
        (Layout::OrdinarySss, 5, 0x6900_0517_945c_cdf9, 0, Stage::BigBattlefield),
        (Layout::OrdinarySss, 6, 0x6900_060c_40bf_5050, 0, Stage::FinalDestination),
        (Layout::Sss, 0, 0x6900_6d11_6b90_4091, 0, Stage::Training),
        (Layout::Sss, 1, 0x6900_0415_4b5c_4392, 0, Stage::Battlefield),
        (Layout::Sss, 2, 0x6900_8817_1954_c00c, 0, Stage::SmallBattlefield),
        (Layout::Sss, 3, 0x6900_0517_945c_cdf9, 0, Stage::BigBattlefield),
        (Layout::Sss, 4, 0x6900_060c_40bf_5050, 0, Stage::FinalDestination),
    ] {
        let mut sample = facts(TRAINING, panel, kind);
        sample.layout = layout;
        sample.records[0] = Preview { kind, panel, form };
        assert_eq!(stock_stage(layout, panel as u16), Some(stage));
        assert_eq!(qualified_stage(sample), Some(stage));
    }
    for (layout, panel) in [(Layout::Css, 0), (Layout::Sss, 5), (Layout::OrdinarySss, 7)] {
        assert_eq!(stock_stage(layout, panel), None);
    }
}

#[test]
fn every_training_panel_agrees_on_its_vector_kind() {
    let grid = include_bytes!("layouts/sss.bin");
    assert_eq!(grid.len(), 16 + 116 * 24);
    for (i, row) in grid[16..].as_chunks::<24>().0.iter().enumerate() {
        let kind = u64::from_le_bytes(row[..8].try_into().unwrap());
        let panel = i as i32;
        let mut s = facts(TRAINING, panel, kind);
        s.records[0] = Preview { kind, panel, form: 0 };
        assert_eq!(qualified_panel(s).map(|k| k.get()), Some(kind), "panel {i}");
        assert_eq!(qualified_stage(s).is_some(), i < 5, "panel {i}");
    }
}

#[test]
fn an_unnamed_panel_needs_the_same_agreement() {
    let kind = 0x6900_2b16_c133_cba8;
    let mut s = facts(TRAINING, 41, kind);
    s.records[0] = Preview { kind, panel: 41, form: 0 };
    assert_eq!(qualified_panel(s).map(|k| k.get()), Some(kind));
    assert_eq!(qualified_stage(s), None);
    let mut second = s.records;
    second[1] = s.records[0];
    let mut other_form = s.records;
    other_form[0].form = 1;
    let mut zero = s.records;
    zero[0].kind = 0;
    for bad in [
        StageFacts { tab: 1, ..s },
        StageFacts { slot: 1, ..s },
        StageFacts { actor_hover: 42, ..s },
        StageFacts { getter: 42, ..s },
        StageFacts { grid_kind: kind ^ 1, ..s },
        StageFacts { records: second, ..s },
        StageFacts { records: other_form, ..s },
        StageFacts { grid_kind: 0, records: zero, ..s },
    ] {
        assert_eq!(qualified_panel(bad), None);
    }
}

#[test]
fn every_ordinary_panel_agrees_on_its_vector_kind() {
    let layout = ordinary_layout(ORDINARY, 118).unwrap();
    for (i, row) in ORDINARY[16..].as_chunks::<24>().0.iter().enumerate() {
        let kind = u64::from_le_bytes(row[..8].try_into().unwrap());
        let panel = i as i32;
        let mut s = facts(TRAINING, panel, kind);
        s.layout = layout;
        s.records[0] = Preview { kind, panel, form: crate::stage::preview_form(layout, panel, kind) };
        assert_eq!(qualified_panel(s).map(|k| k.get()), Some(kind), "panel {i}");
        assert_eq!(qualified_stage(s).is_some(), i < 7, "panel {i}");
    }
}
