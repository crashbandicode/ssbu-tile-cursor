use super::*;

pub(crate) fn measured_facts() -> CoinFacts {
    CoinFacts {
        flags: [1, 1, 1, 1, 1, 0, 0, 0],
        rest: [(576.0, -77.0), (576.0, -77.0)],
        pane: Some((576.0, -77.0)),
    }
}

pub(crate) fn area() -> Rect {
    Rect { xmin: -960.0, xmax: 960.0, ymin: -152.0, ymax: 458.0 }
}

fn offered(cpu: &CoinFacts) -> Coins {
    let mut coins = Coins { pointed: None, at: [None; css::SLOTS] };
    coins.at[0] = coin_offer(0, &measured_facts(), area());
    coins.at[1] = coin_offer(1, cpu, area());
    coins
}

fn training(tiles: usize, p1_pad: (i32, i32)) -> SelectFacts {
    SelectFacts { tiles, seats: 2, pads: [Some(p1_pad), Some((0, -1))], hand: true }
}

#[test]
fn the_take_scope_holds_whatever_fighter_tiles_the_select_shows() {
    for tiles in [87, 85, 80, 75] {
        assert!(take_scope(&training(tiles, (0, 0))));
    }
}

#[test]
fn l3_b_at_ready_takes_the_cpu_coin_on_the_cards_fighter_select() {
    let coins = take_scope(&training(85, (0, 0))).then(|| offered(&measured_facts()));
    assert_eq!(take(true, 0, coins.as_ref()), Take::Coin(1));
    assert_eq!(take_registers(Take::Coin(1), 0, 1), (1, 1));
    assert_eq!(take_registers(Take::Coin(1), u32::MAX, 1), (1, 1));
}

#[test]
fn a_full_hand_l3_b_never_backs_out_on_the_cards_fighter_select_with_instant_back() {
    let scope = take_scope(&training(85, (0, 0)));
    let mut chord = ChordB::new();
    assert!(chord.update(scope, BUTTON_L3, false));
    for _ in 0..120 {
        assert!(chord.update(scope, BUTTON_L3 | BUTTON_B, true));
    }
    assert!(chord.update(scope, BUTTON_B, true));
    assert!(chord.update(scope, 0, false));
    assert!(!chord.hidden());
    assert_eq!(take(true, 0, None), Take::Native);
}

#[test]
fn the_take_scope_does_not_ask_which_pad_plays_seat_zero() {
    for pad in [(0, 0), (0, 1), (0, 8), (1, -1), (2, -1)] {
        assert!(take_scope(&training(87, pad)));
    }
    assert!(!take_scope(&training(87, (0, -1))));
}

#[test]
fn other_fighter_selects_stay_out_of_the_take_scope() {
    let facts = training(87, (0, 0));
    for seats in [8, 1] {
        assert!(!take_scope(&SelectFacts { seats, ..facts }));
    }
    assert!(!take_scope(&SelectFacts { pads: [Some((0, 0)), Some((0, 1))], ..facts }));
    assert!(!take_scope(&SelectFacts { pads: [None, facts.pads[1]], ..facts }));
    assert!(!take_scope(&SelectFacts { pads: [facts.pads[0], None], ..facts }));
    assert!(!take_scope(&SelectFacts { hand: false, ..facts }));
}

#[test]
fn l3_b_presses_are_logged_with_the_select_facts() {
    let line = |facts: SelectFacts, take: Take| {
        let (a, b) = pack_chord(Screen::Css, &facts, take);
        let mut line = Line::<160>::new();
        describe(&RawEvent { tick: 0, code: EV_CHORD, a, b }, &mut line).unwrap();
        core::str::from_utf8(line.as_bytes()).unwrap().strip_prefix("0 ").unwrap().to_owned()
    };
    let card = training(85, (0, 0));
    let coins = take_scope(&card).then(|| offered(&measured_facts()));
    assert_eq!(
        line(card, take(true, 0, coins.as_ref())),
        "chord screen=css tiles=85 seats=2 pad0=0:0 pad1=0:-1 hand=1 take=p2"
    );
    assert_eq!(
        line(card, take(true, 0, None)),
        "chord screen=css tiles=85 seats=2 pad0=0:0 pad1=0:-1 hand=1 take=native"
    );
    assert_eq!(
        line(SelectFacts { tiles: 87, seats: 8, pads: [None, None], hand: false }, Take::Native),
        "chord screen=css tiles=87 seats=8 pad0=? pad1=? hand=0 take=native"
    );
    assert_eq!(
        line(training(85, (0, 70000)), Take::Nothing),
        "chord screen=css tiles=85 seats=2 pad0=0:32767 pad1=0:-1 hand=1 take=none"
    );
}

#[test]
fn l3_b_takes_the_cpu_coin_into_an_empty_hand() {
    let coins = offered(&measured_facts());
    assert!(coins.at[0].is_some() && coins.at[1].is_some());
    assert_eq!(take(true, 0, Some(&coins)), Take::Coin(1));
    assert_eq!(take_registers(Take::Coin(1), u32::MAX, 1), (1, 1));
    assert_eq!(take_registers(Take::Coin(1), 0, 1), (1, 1));
}

#[test]
fn l3_b_does_nothing_while_the_cpu_coin_is_not_offered() {
    let mut moving = measured_facts();
    moving.rest[1].0 += 0.001;
    let coins = offered(&moving);
    assert!(coins.at[0].is_some() && coins.at[1].is_none());
    assert_eq!(take(true, 0, Some(&coins)), Take::Nothing);
    assert_eq!(take_registers(Take::Nothing, 0, 1), (u32::MAX, 0));
    assert_eq!(take_registers(Take::Nothing, 1, 1), (u32::MAX, 0));
}

#[test]
fn plain_b_and_other_selects_keep_the_games_b() {
    let coins = offered(&measured_facts());
    assert_eq!(take(false, 0, Some(&coins)), Take::Native);
    assert_eq!(take(true, 1, Some(&coins)), Take::Native);
    assert_eq!(take(true, 0, None), Take::Native);
    for (pointed, own) in [(u32::MAX, 0), (0, 1), (1, 1)] {
        assert_eq!(take_registers(Take::Native, pointed, own), (pointed, own));
    }
}

#[test]
fn l3_b_presses_are_counted_once_per_press() {
    let chord = BUTTON_L3 | BUTTON_B;
    let samples = [0, BUTTON_L3, chord, chord, BUTTON_L3, chord, 0, BUTTON_B, chord, 0, chord | BUTTON_RIGHT];
    let mut press = TakePress::new();
    let indices: Vec<_> = samples.into_iter().enumerate()
        .filter_map(|(index, buttons)| press.update(buttons).then_some(index))
        .collect();
    assert_eq!(indices, [2, 5, 10]);
    let mut first = TakePress::new();
    assert!(!first.update(chord));
    assert!(!first.update(chord));
    let mut b_alone = TakePress::new();
    assert!(!b_alone.update(0));
    assert!(!b_alone.update(BUTTON_B));
}

#[test]
fn take_events_are_logged_with_the_coin() {
    let (a, b) = pack_take(Screen::Css, 1);
    let mut line = Line::<128>::new();
    describe(&RawEvent { tick: 0, code: EV_TAKE, a, b }, &mut line).unwrap();
    let text = core::str::from_utf8(line.as_bytes()).unwrap().strip_prefix("0 ").unwrap();
    assert_eq!(text, "take screen=css token=p2");
}

#[test]
fn l3_b_with_p1s_own_coin_in_the_hand_never_reaches_the_back_hold() {
    let mut chord = ChordB::new();
    assert!(chord.update(true, BUTTON_L3, false));
    for i in 0..120 {
        assert!(chord.update(true, BUTTON_L3 | BUTTON_B, i >= 11));
    }
    let mut instant = ChordB::new();
    assert!(instant.update(true, BUTTON_L3, false));
    assert!(instant.update(true, BUTTON_L3 | BUTTON_B, true));
    assert!(chord.update(true, 0, false));
    assert!(!chord.hidden());
    assert!(!chord.update(true, 0, false));
}

#[test]
fn the_chord_stays_hidden_when_l3_is_released_first() {
    let mut chord = ChordB::new();
    assert!(chord.update(true, BUTTON_L3 | BUTTON_B, false));
    for _ in 0..80 {
        assert!(chord.update(true, BUTTON_B, true));
    }
    assert!(chord.update(true, 0, true));
    assert!(chord.update(true, 0, false));
    assert!(!chord.hidden());
    assert!(!chord.update(true, BUTTON_B, true));
}

#[test]
fn a_plain_b_is_never_hidden() {
    let mut chord = ChordB::new();
    for held in [false, true] {
        for _ in 0..100 {
            assert!(!chord.update(true, BUTTON_B, held));
        }
    }
    assert!(!chord.update(false, BUTTON_L3 | BUTTON_B, true));
    assert!(!chord.hidden());
}

#[test]
fn b_before_l3_is_hidden_from_the_moment_l3_goes_down() {
    let mut chord = ChordB::new();
    assert!(!chord.update(true, BUTTON_B, false));
    assert!(!chord.update(true, BUTTON_B, true));
    assert!(chord.update(true, BUTTON_L3 | BUTTON_B, true));
    assert!(chord.update(true, BUTTON_B, true));
    assert!(chord.update(true, 0, false));
    assert!(!chord.update(true, 0, false));
}

#[test]
fn a_tap_the_pad_no_longer_shows_is_hidden_while_the_game_reports_it() {
    let mut chord = ChordB::new();
    assert!(chord.update(true, BUTTON_L3, true));
    assert!(chord.hidden());
    assert!(chord.update(true, BUTTON_L3, false));
    assert!(!chord.update(true, 0, false));
}

#[test]
fn leaving_the_scope_ends_the_chord() {
    let mut chord = ChordB::new();
    assert!(chord.update(true, BUTTON_L3 | BUTTON_B, true));
    assert!(!chord.update(false, BUTTON_L3 | BUTTON_B, true));
    assert!(!chord.hidden());
    assert!(!chord.update(true, BUTTON_B, true));
}

/// Fighter tiles of the selects seen so far: 84 and 85 in the card's log, 87 in the Eden capture.
const ROSTERS: [usize; 3] = [84, 85, 87];

#[test]
fn at_ready_l3_b_takes_the_cpu_coin_on_84_85_and_87_tiles() {
    for tiles in ROSTERS {
        let coins = take_scope(&training(tiles, (0, 0))).then(|| offered(&measured_facts()));
        assert_eq!(take(true, 0, coins.as_ref()), Take::Coin(1), "{tiles} tiles");
        assert_eq!(take_registers(Take::Coin(1), 0, 1), (1, 1));
    }
}

#[test]
fn a_full_hand_l3_b_does_nothing_and_never_backs_out_on_84_85_and_87_tiles() {
    for tiles in ROSTERS {
        let scope = take_scope(&training(tiles, (0, 0)));
        assert_eq!(take(true, 0, None), Take::Native);
        let mut chord = ChordB::new();
        assert!(chord.update(scope, BUTTON_L3, false), "{tiles} tiles");
        for _ in 0..120 {
            assert!(chord.update(scope, BUTTON_L3 | BUTTON_B, true), "{tiles} tiles");
        }
        assert!(chord.update(scope, 0, false), "{tiles} tiles");
        assert!(!chord.hidden());
    }
}

#[test]
fn plain_b_is_the_games_on_84_85_and_87_tiles() {
    for tiles in ROSTERS {
        let scope = take_scope(&training(tiles, (0, 0)));
        let coins = scope.then(|| offered(&measured_facts()));
        assert_eq!(take(false, 0, coins.as_ref()), Take::Native, "{tiles} tiles");
        assert_eq!(take_registers(Take::Native, 0, 1), (0, 1));
        let mut chord = ChordB::new();
        for held in [false, true] {
            for _ in 0..100 {
                assert!(!chord.update(scope, BUTTON_B, held), "{tiles} tiles");
            }
        }
        assert!(!chord.hidden());
        let mut press = TakePress::new();
        assert!(!press.update(0));
        assert!(!press.update(BUTTON_B));
    }
}

#[test]
fn the_scope_is_trainings_two_seat_select_only_on_84_85_and_87_tiles() {
    for tiles in ROSTERS {
        let facts = training(tiles, (0, 0));
        assert!(take_scope(&facts), "{tiles} tiles");
        let others = [
            SelectFacts { seats: 8, ..facts },
            SelectFacts { seats: 8, pads: [Some((0, 0)), Some((0, 1))], ..facts },
            SelectFacts { pads: [Some((0, 0)), Some((0, 1))], ..facts },
            SelectFacts { seats: 1, pads: [Some((0, 0)), None], ..facts },
            SelectFacts { hand: false, ..facts },
        ];
        for other in others {
            let scope = take_scope(&other);
            assert!(!scope, "{other:?}");
            let coins = scope.then(|| offered(&measured_facts()));
            assert_eq!(take(true, 0, coins.as_ref()), Take::Native, "{other:?}");
            assert!(!ChordB::new().update(scope, BUTTON_L3 | BUTTON_B, true), "{other:?}");
        }
    }
}

#[test]
fn the_captured_layout_knows_neither_roster_of_the_card_and_the_scope_does_not_ask_it() {
    for tiles in [84, 85] {
        assert_eq!(crate::layout::Layout::identify(Screen::Css, tiles, [0, 0], |_| ([0, 0], [0, 0])), None);
        assert!(take_scope(&training(tiles, (0, 0))), "{tiles} tiles");
    }
}
