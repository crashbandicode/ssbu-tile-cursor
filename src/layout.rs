//! Ordered stock picker-grid identities and geometry from the qualified 13.0.5 release.
use crate::model::Screen;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layout {
    Css,
    JoinedCss,
    Sss,
    OrdinarySss,
}

impl Layout {
    pub fn name(self) -> &'static str {
        match self {
            Self::Css => "css.9f1fb03bf7c98fb9",
            Self::JoinedCss => "css.a12543e1a0fd0df7",
            Self::Sss => "sss.9892b3a32e5c0164",
            Self::OrdinarySss => "sss.5008a63ffaa7de18",
        }
    }

    pub fn stage_count(self) -> Option<usize> {
        match self {
            Self::Sss => Some(116),
            Self::OrdinarySss => Some(118),
            Self::Css | Self::JoinedCss => None,
        }
    }

    /// Native panel index into the generated stock fighter catalogue. The card
    /// layout omits Piranha Plant and Mii Swordfighter. identify() checks every
    /// ordered primary/alternate word and rectangle before selecting this map.
    pub fn css_index(self, panel: u16) -> Option<u16> {
        match self {
            Self::Css if panel < 87 => Some(panel),
            Self::JoinedCss if panel < 85 => Some(panel + u16::from(panel >= 71) + u16::from(panel >= 83)),
            _ => None,
        }
    }

    /// Fingerprint the bounds, ordered typed entries and each rectangle in place.
    /// Reference capture bytes are host-test fixtures and do not enter the NRO.
    pub fn identify(
        screen: Screen,
        count: usize,
        bounds: [u64; 2],
        mut row: impl FnMut(usize) -> ([u64; 2], [u64; 2]),
    ) -> Option<Self> {
        let (layout, expected) = match (screen, count) {
            (Screen::Css, 85) => (Self::JoinedCss, 0xa125_43e1_a0fd_0df7),
            (Screen::Css, 87) => (Self::Css, 0x94d7_3f6e_a8ed_a7e2),
            (Screen::Sss, 116) => (Self::Sss, 0xd8c7_5452_465e_7857),
            (Screen::Sss, 118) => (Self::OrdinarySss, 0x5008_a63f_faa7_de18),
            _ => return None,
        };
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut add = |word: u64| {
            hash = (hash ^ word).wrapping_mul(0x100_0000_01b3);
        };
        for word in bounds {
            add(word);
        }
        for i in 0..count {
            let (kinds, rect) = row(i);
            add(kinds[0]);
            if screen == Screen::Css {
                add(kinds[1]);
            }
            add(rect[0]);
            add(rect[1]);
        }
        (hash == expected).then_some(layout)
    }
}

/// Resolve Up from the carried local hand below a qualified native grid.
pub fn css_entry_destination(
    layout: Layout, room_hand: bool, position: (f32, f32), raw_hover: Option<i32>,
    tiles: &(impl crate::model::Tiles + ?Sized), bounds: &crate::model::Rect,
) -> Option<u16> {
    let last = tiles.count().checked_sub(1)?;
    if layout.css_index(u16::try_from(last).ok()?).is_none() || raw_hover != Some(-1)
        || !bounds.contains(position.0, position.1) || position.1 >= tiles.rect(last).ymin
        || (!room_hand && !supported_css_entry(Some(layout), position, None, raw_hover))
    {
        return None;
    }
    let step = crate::model::neighbour(tiles, position, crate::model::Dir::Up, bounds);
    u16::try_from(step.to?).ok()
}

pub fn supported_css_entry(
    layout: Option<Layout>,
    position: (f32, f32),
    at: Option<u16>,
    raw_hover: Option<i32>,
) -> bool {
    layout == Some(Layout::Css)
        && position == (-599.0, -236.0)
        && at.is_none()
        && raw_hover == Some(-1)
}
