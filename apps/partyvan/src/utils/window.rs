use dioxus::desktop::muda::dpi::Size;
#[cfg(target_os = "windows")]
use dioxus::desktop::tao::platform::windows::WindowBuilderExtWindows;
use dioxus::desktop::LogicalSize;
use dioxus::prelude::*;
use dioxus::prelude::{asset, Asset};
use tao::window::WindowBuilder;

use crate::utils::icon::load_icon_sync_inner;

const WINDOW_ICON: Asset = asset!("/assets/icons/icon-512.png");

pub fn window_builder() -> WindowBuilder {
    let mut builder = WindowBuilder::new()
        .with_title("PartyVan")
        .with_window_icon(load_icon_sync_inner(&WINDOW_ICON))
        .with_inner_size(Size::Logical(LogicalSize {
            width: 300.0,
            height: 200.0,
        }))
        .with_resizable(false)
        .with_maximized(false)
        .with_maximizable(false);

    #[cfg(target_os = "windows")]
    {
        builder = builder.with_taskbar_icon(crate::utils::icon::load_icon_sync_inner(&WINDOW_ICON));
    }

    builder
}
