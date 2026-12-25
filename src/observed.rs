//! Discovery and observed owner callbacks. `main` is the only hook installer.
#[path = "p1.rs"]
mod p1;
#[path = "stage_reader.rs"]
mod stage_reader;
use super::*;
use crate::provider::{Api, Discovery, Header, Mailbox, Owner, Publisher, Registered};
use core::mem::MaybeUninit;

struct MainOwner(UnsafeCell<Owner>);
// SAFETY: only the two accepted, main-thread CSS/SSS callbacks use this value.
unsafe impl Sync for MainOwner {}
static OWNER: MainOwner = MainOwner(UnsafeCell::new(Owner::new()));
static MAIL: Mailbox = Mailbox::new();

/// Retained for this boot, since an exceptionally late first lookup may signal
/// after startup times out. This handle is never used from an input callback.
struct StartupEvent(UnsafeCell<MaybeUninit<nn::os::EventType>>);
unsafe impl Sync for StartupEvent {}
static FIRST_POLL: StartupEvent = StartupEvent(UnsafeCell::new(MaybeUninit::uninit()));
static INSTALL_FINISHED: StartupEvent = StartupEvent(UnsafeCell::new(MaybeUninit::uninit()));
static REGISTERED_AT_START: StartupEvent = StartupEvent(UnsafeCell::new(MaybeUninit::uninit()));

fn event() -> *mut nn::os::EventType {
    FIRST_POLL.0.get().cast()
}

pub(super) fn initialize() {
    unsafe {
        for e in [
            event(),
            INSTALL_FINISHED.0.get().cast(),
            REGISTERED_AT_START.0.get().cast(),
        ] {
            nn::os::InitializeEvent(e, false, nn::os::EventClearMode_EventClearMode_ManualClear);
        }
    }
}

pub(super) fn installation_reported() {
    unsafe { nn::os::SignalEvent(INSTALL_FINISHED.0.get().cast()) };
}

pub(super) fn wait_for_registration() -> bool {
    // The normal first lookup is immediately due. A delayed/failed writer
    // must never hold plugin loading indefinitely or patch a live hook.
    let completed = unsafe {
        nn::os::TimedWaitEvent(
            event(),
            nn::TimeSpan {
                nanoseconds: 100_000_000,
            },
        )
    };
    completed && unsafe { nn::os::TryWaitEvent(REGISTERED_AT_START.0.get().cast()) }
}

/// The owned ELF PT_LOAD maps file offset 0x4f17f3c to virtual 0x4f16f3c.
/// Validate name, type, length and all 20 bytes before any optional owner read.
pub(super) fn stock_build() -> bool {
    const NOTE: [u8; 36] = [
        4, 0, 0, 0, 20, 0, 0, 0, 3, 0, 0, 0, 71, 78, 85, 0, 0x21, 0x45, 0x0c, 0x64, 0x7b, 0x8c,
        0x59, 0x40, 0xed, 0x5b, 0x68, 0x21, 0x8e, 0xa1, 0x28, 0xfd, 0x3c, 0x5d, 0x59, 0x7d,
    ];
    unsafe {
        let addr = getRegionAddress(Region::Text) as usize + 0x4f16f3c;
        addr >= getRegionAddress(Region::Rodata) as usize
            && addr + NOTE.len() <= getRegionAddress(Region::Data) as usize
            && core::slice::from_raw_parts(addr as *const u8, NOTE.len()) == NOTE
    }
}

// The normal-stage preview uses the first typed u64 of the 0x18-stride stage record.
const SSS_KIND: Site = Site {
    name: "sss_typed_grid_kind",
    offset: 0x1b34584,
    guard: [
        0x18, 0x69, 0x6a, 0xf8, 0x28, 0xbf, 0x40, 0xf9, 0x00, 0x05, 0x40, 0xf9, 0x94, 0xf7, 0x5d,
        0x94, 0x1f, 0x9f, 0x40, 0xf2, 0x09, 0x1f, 0x48, 0x92, 0xe8, 0x07, 0x9f, 0x1a, 0x3f, 0x01,
        0x17, 0xeb, 0xea, 0x17, 0x9f, 0x1a, 0x5a, 0x01, 0x08, 0x0a, 0x08, 0x9c, 0x40, 0x92, 0xda,
        0x02, 0x00, 0x36, 0x0a, 0x1c, 0x48, 0x92, 0x5f, 0x01, 0x17, 0xeb, 0x04, 0x09, 0x40, 0xfa,
        0x60, 0x02, 0x00, 0x54,
    ],
};

/// Validate optional reader witnesses only after successful bridge registration.
pub(super) fn optional_mismatch() -> Option<&'static str> {
    p1::GUARDS
        .iter()
        .chain(core::iter::once(&SSS_KIND))
        .chain(stage_reader::GUARDS)
        .find(|site| !unsafe { guard_matches(site) })
        .map(|s| s.name)
}

pub(super) fn take_mismatch() -> Option<&'static str> {
    if !stock_build() {
        return Some("build_id");
    }
    p1::GUARDS.iter().chain(model::TAKE_SITES)
        .find(|site| !unsafe { guard_matches(site) })
        .map(|site| site.name)
}

pub(super) fn prepare_stage() {
    stage_reader::prepare(unsafe { getRegionAddress(Region::Text) } as u64);
}
pub(super) unsafe fn stage_getter(ctx: &InlineCtx) {
    stage_reader::getter(ctx);
}
pub(super) unsafe fn stage_resumed(object: u64) {
    let owner = &mut *OWNER.0.get();
    if stage_reader::finish(object, &mut owner.latest) {
        MAIL.offer(owner.latest);
    }
}

pub(super) struct Worker {
    start: u64,
    discovery: Discovery,
    provider: Option<Registered>,
    publisher: Publisher,
}

impl Worker {
    pub(super) fn start() -> Self {
        let now = tick();
        let mut worker = Self {
            start: now,
            discovery: Discovery::default(),
            provider: None,
            publisher: Publisher::default(),
        };
        worker.discover(now);
        if worker.provider.is_some() {
            unsafe { nn::os::SignalEvent(REGISTERED_AT_START.0.get().cast()) };
        }
        unsafe {
            nn::os::SignalEvent(event());
            // Preserve install-line-before-data ordering of the accepted logger.
            nn::os::WaitEvent(INSTALL_FINISHED.0.get().cast());
        }
        worker
    }

    fn discover(&mut self, now: u64) {
        if !self.discovery.due(now.saturating_sub(self.start)) {
            return;
        }
        let mut symbol = 0;
        let rc = unsafe {
            nn::ro::LookupSymbol(&mut symbol, c"ssbu_hw_bridge_state_api_v1".as_ptr().cast())
        };
        if rc != 0 || symbol == 0 {
            return;
        }
        // Found once. Reject malformed exports and duplicate registration for the boot.
        self.discovery.finish();
        let get: unsafe extern "C" fn() -> *const Api = unsafe { core::mem::transmute(symbol) };
        let api = unsafe { get() };
        if api.is_null() || !(api as usize).is_multiple_of(core::mem::align_of::<Api>()) {
            return;
        }
        // Inspect only the prefix until struct_size proves the whole table exists.
        let header = unsafe { api.cast::<Header>().read() };
        if header.compatible() {
            self.provider = Registered::register(unsafe { &*api });
        }
    }

    pub(super) fn poll(&mut self) {
        let now = tick();
        if self.provider.is_none() {
            self.discover(now);
        }
        if let Some(provider) = self.provider {
            self.publisher
                .poll(now, MAIL.read(), |bytes| provider.send(bytes));
        }
    }
}

/// Compare stable stock fields directly while the registered owner holds the vector.
unsafe fn grid(screen: Screen, view: &View) -> Option<crate::layout::Layout> {
    let b = view.cursor + cursor::BOUNDS as u64;
    crate::layout::Layout::identify(
        screen,
        view.tiles.count,
        [read_u64(b), read_u64(b + 8)],
        |i| {
            let base = view.tiles.begin + i as u64 * view.tiles.stride;
            let rect = base + view.tiles.rect;
            let alternate = if screen == Screen::Css {
                read_u64(base + 8)
            } else {
                0
            };
            (
                [read_u64(base), alternate],
                [read_u64(rect), read_u64(rect + 8)],
            )
        },
    )
}

pub(super) unsafe fn css_view_for_local_pad(css: u64) -> Option<View> {
    let seat = p1::read_local_seat(css);
    // In the eight-seat roster player zero may be a remote hand. Only the direct pad identifies ours.
    let players = css + model::css::PLAYERS as u64;
    let bytes = read_u64(players + 8).checked_sub(read_u64(players))?;
    if bytes == (16 * model::css::SLOTS) as u64 && seat.is_none() {
        return None;
    }
    css_view(css, seat)
}

unsafe fn offered(layout: Option<crate::layout::Layout>, css: u64, view: &View) -> Option<Coins> {
    (layout == Some(crate::layout::Layout::Css)).then(|| p1::coins(css, view)).flatten()
}

pub(super) unsafe fn take_coins(css: u64, view: &View) -> Option<Coins> {
    p1::coins(css, view)
}

pub(super) unsafe fn select_facts(css: u64, view: &View) -> model::SelectFacts {
    p1::select_facts(css, view).0
}

pub(super) unsafe fn observe(screen: Screen, object: u64, view: Option<View>) {
    stage_reader::close_update();
    let owner = &mut *OWNER.0.get();
    let now = tick();
    let Some(view) = view else {
        pad_gap();
        owner.begin(None, now);
        MAIL.offer(owner.latest);
        return;
    };
    let previous_token = owner.latest.hand_carried;
    let previous_seat = owner.latest.local_seat;
    let previous_grid = owner.latest.grid;
    owner.begin(
        Some((
            screen,
            object,
            view.cursor,
            view.tiles.begin,
            view.tiles.count,
        )),
        now,
    );
    // on_screen is the accepted movement implementation, called exactly once.
    // It is also the sole producer during this synchronous owner invocation.
    // Its STEP record is emitted after the native target write (or a blocked edge).
    let first = EVENT_HEAD.load(Ordering::Relaxed);
    let layout = grid(screen, &view);
    let coins = if screen == Screen::Css {
        offered(layout, object, &view)
    } else {
        None
    };
    on_screen(screen, object, &view, coins.as_ref());
    let last = EVENT_HEAD.load(Ordering::Relaxed);
    let sample = &mut owner.latest;
    sample.step.take_ack = TAKE_ACK.load(Ordering::Relaxed);
    sample.step.take_applied = TAKE_APPLIED.load(Ordering::Relaxed);
    let current = read_point(view.cursor + cursor::CURRENT as u64);
    let target = read_point(view.cursor + cursor::TARGET as u64);
    sample.at = tile_at(&view.tiles, current).map(|i| i as u16);
    sample.target = tile_at(&view.tiles, target).map(|i| i as u16);
    sample.hand_carried = view.token.map(|i| i as u16);
    if screen == Screen::Css && sample.hand_carried != previous_token {
        // A placed or reacquired token begins a new action scope on the same layout.
        sample.step.new_owner();
    }
    let raw_hover = view
        .records
        .zip(view.token.and_then(model::css::hover_record))
        .map(|(p, off)| read_i32(p + off as u64));
    sample.hover = raw_hover
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&i| i < view.tiles.count)
        .map(|i| i as u16);
    // A fresh pair of still owner frames is required even before the first step.
    let rest = (current == target).then_some((sample.generation, view.cursor, current));
    sample.resting = rest.is_some() && *REST.0.get() == rest;
    *REST.0.get() = rest;
    if last - first > 3 {
        // An ordinary update can emit SETTLED, STEP and BLOCKED. A SCREEN
        // update resets the input and settle cursor, so it takes only the
        // newest sample, emits at most one of STEP or BLOCKED, and no SETTLED.
        owner.begin(None, now);
        MAIL.offer(owner.latest);
        return;
    }
    for index in first..last {
        let slot = &EVENTS[(index % EVENT_RING as u64) as usize];
        let code = slot.code.load(Ordering::Relaxed) as u8;
        match code {
            EV_STEP => sample.step.emitted(slot.a.load(Ordering::Relaxed)),
            EV_TOKEN => sample.step.token_emitted(slot.a.load(Ordering::Relaxed)),
            EV_BLOCKED => {
                let presses = model::unpack_blocked(slot.a.load(Ordering::Relaxed))
                    .into_iter()
                    .map(u64::from)
                    .sum::<u64>();
                sample.step.blocked = sample.step.blocked.saturating_add(presses);
            }
            EV_SETTLED => {
                let record = slot.a.load(Ordering::Relaxed);
                // Require the original settle_token's native hover AND today's
                // current-token hover. Pickup may switch tokens during easing.
                if sample.at == Some((record >> 16) as u16)
                    && (screen == Screen::Sss || sample.hover == Some((record >> 32) as u16))
                {
                    // On SSS this records only the accepted two-frame rest. The wire
                    // releases the ACK only upon agreement with the live stage actor.
                    let native = if screen == Screen::Sss {
                        sample.at
                    } else {
                        sample.hover
                    };
                    sample.step.settled(sample.at, native, sample.hand_carried);
                }
            }
            _ => {}
        }
    }
    sample.grid = layout;
    if screen == Screen::Css {
        p1::collect(object, &view, coins.as_ref(), sample);
        sample.hand_steppable = view.steppable;
        if let Some(layout) = sample.grid.filter(|_| view.steppable && sample.resting
            && sample.local_seat.is_some() && sample.own_token == crate::provider::P1Token::Held
            && view.token == sample.local_seat.map(usize::from) && sample.at.is_none() && raw_hover == Some(-1))
        {
            let players = object + model::css::PLAYERS as u64;
            let room_hand = read_u64(players + 8).checked_sub(read_u64(players)) == Some(16 * model::css::SLOTS as u64);
            let bounds = p1::rect_at(view.cursor + cursor::BOUNDS as u64);
            sample.entry_to = crate::layout::css_entry_destination(layout, room_hand, current, raw_hover, &view.tiles, &bounds);
        }
    }
    sample.rebind(screen, previous_seat, previous_grid);
    if screen == Screen::Sss {
        sample.hand_steppable = view.steppable;
        if stage_reader::begin(object, &view, sample) {
            return;
        }
    }
    MAIL.offer(*sample);
}

type Rest = Option<(u64, u64, (f32, f32))>;
struct MainRest(UnsafeCell<Rest>);
// SAFETY: identical ownership to OWNER; no runtime worker touches cursor identity.
unsafe impl Sync for MainRest {}
static REST: MainRest = MainRest(UnsafeCell::new(None));
