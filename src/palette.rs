// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::{Hsla, rgb};

pub(crate) const RAIL_WIDTH: f32 = 48.;
pub(crate) const TAB_HEIGHT: f32 = 35.;
pub(crate) const FOOTER_HEIGHT: f32 = 22.;
pub(crate) const WORKSPACE_PADDING: f32 = 8.;
pub(crate) const PANEL_GAP: f32 = 6.;

/// Workspace chrome, independent of the chessboard colors.
pub(crate) struct Palette {
    pub background: Hsla,
    pub panel: Hsla,
    pub raised: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub selection: Hsla,
}

impl Palette {
    pub(crate) fn new(dark: bool) -> Self {
        let colors = if dark {
            [
                0x1a1b1e, 0x25262b, 0x2c2e33, 0x373a40, 0xe9ecef, 0xc1c2c5, 0x339af0, 0x243b53,
            ]
        } else {
            [
                0xf0f2f5, 0xffffff, 0xe5e9ef, 0xcdd3db, 0x252a32, 0x606b78, 0x215f9d, 0xd4e5f7,
            ]
        };
        Self {
            background: rgb(colors[0]).into(),
            panel: rgb(colors[1]).into(),
            raised: rgb(colors[2]).into(),
            border: rgb(colors[3]).into(),
            text: rgb(colors[4]).into(),
            muted: rgb(colors[5]).into(),
            accent: rgb(colors[6]).into(),
            selection: rgb(colors[7]).into(),
        }
    }
}
