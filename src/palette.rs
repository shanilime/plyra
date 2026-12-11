// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::{Hsla, rgb};

pub(crate) const RAIL_WIDTH: f32 = 76.;
pub(crate) const TAB_HEIGHT: f32 = 38.;
pub(crate) const FOOTER_HEIGHT: f32 = 22.;
pub(crate) const WORKSPACE_PADDING: f32 = 12.;
pub(crate) const PANEL_GAP: f32 = 12.;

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
                0x1b1d20, 0x202226, 0x292c31, 0x363a40, 0xe3e6ea, 0x9ca3ad, 0x79b6ef, 0x304d68,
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
