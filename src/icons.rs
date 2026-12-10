use std::borrow::Cow;

use gpui::{AssetSource, Div, SharedString, div, prelude::*, px, rgb, svg};

pub(crate) const TOMATO_RED: u32 = 0xff5846;

pub(crate) struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &[u8] = match path {
            "chevron-down.svg" => include_bytes!("../assets/icons/chevron-down.svg"),
            "chevrons-up.svg" => include_bytes!("../assets/icons/chevrons-up.svg"),
            "circle-half.svg" => include_bytes!("../assets/icons/circle-half.svg"),
            "display-fill.svg" => include_bytes!("../assets/icons/display-fill.svg"),
            "easing-curve.svg" => include_bytes!("../assets/icons/easing-curve.svg"),
            "list-bullets.svg" => include_bytes!("../assets/icons/list-bullets.svg"),
            "tomato.svg" => include_bytes!("../assets/icons/tomato.svg"),
            "tomato-leaves.svg" => include_bytes!("../assets/icons/tomato-leaves.svg"),
            "volume-high.svg" => include_bytes!("../assets/icons/volume-high.svg"),
            "volume-low.svg" => include_bytes!("../assets/icons/volume-low.svg"),
            "volume-medium.svg" => include_bytes!("../assets/icons/volume-medium.svg"),
            "volume-mute.svg" => include_bytes!("../assets/icons/volume-mute.svg"),
            "x.svg" => include_bytes!("../assets/icons/x.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub(crate) fn tomato(size: f32) -> Div {
    // GPUI tints each SVG as a mask, so the fruit and leaves use separate layers.
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .child(
            svg()
                .path("tomato.svg")
                .size_full()
                .text_color(rgb(TOMATO_RED)),
        )
        .child(
            svg()
                .path("tomato-leaves.svg")
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .size_full()
                .text_color(rgb(0x7cc34b)),
        )
}
