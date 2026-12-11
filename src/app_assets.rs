// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString, assets};

pub(crate) struct AppAssets;

const PIECES: &[(&str, &[u8])] = &[
    (
        "pieces/staunty/bB.svg",
        include_bytes!("../assets/pieces/staunty/bB.svg"),
    ),
    (
        "pieces/staunty/bK.svg",
        include_bytes!("../assets/pieces/staunty/bK.svg"),
    ),
    (
        "pieces/staunty/bN.svg",
        include_bytes!("../assets/pieces/staunty/bN.svg"),
    ),
    (
        "pieces/staunty/bP.svg",
        include_bytes!("../assets/pieces/staunty/bP.svg"),
    ),
    (
        "pieces/staunty/bQ.svg",
        include_bytes!("../assets/pieces/staunty/bQ.svg"),
    ),
    (
        "pieces/staunty/bR.svg",
        include_bytes!("../assets/pieces/staunty/bR.svg"),
    ),
    (
        "pieces/staunty/wB.svg",
        include_bytes!("../assets/pieces/staunty/wB.svg"),
    ),
    (
        "pieces/staunty/wK.svg",
        include_bytes!("../assets/pieces/staunty/wK.svg"),
    ),
    (
        "pieces/staunty/wN.svg",
        include_bytes!("../assets/pieces/staunty/wN.svg"),
    ),
    (
        "pieces/staunty/wP.svg",
        include_bytes!("../assets/pieces/staunty/wP.svg"),
    ),
    (
        "pieces/staunty/wQ.svg",
        include_bytes!("../assets/pieces/staunty/wQ.svg"),
    ),
    (
        "pieces/staunty/wR.svg",
        include_bytes!("../assets/pieces/staunty/wR.svg"),
    ),
];

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = PIECES.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(*bytes)));
        }

        assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = assets::Assets.list(path)?;
        paths.extend(
            PIECES
                .iter()
                .filter(|(name, _)| name.starts_with(path))
                .map(|(name, _)| SharedString::from(*name)),
        );
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_staunty_pieces_are_embedded() {
        assert_eq!(PIECES.len(), 12);
        for (path, _) in PIECES {
            let bytes = AppAssets.load(path).unwrap().unwrap();
            assert!(bytes.windows(4).any(|window| window == b"<svg"));
        }
    }
}
