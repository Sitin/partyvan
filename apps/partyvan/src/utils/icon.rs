use dioxus::prelude::Asset;
use tao::window::Icon;
use tokio::runtime::{Handle, Runtime};
use tokio::task::block_in_place;

pub async fn load_icon(asset: &Asset) -> Option<Icon> {
    let data = dioxus_asset_resolver::read_asset_bytes(asset).await.ok()?;

    let (icon_rgba, icon_width, icon_height) = {
        // alternatively, you can embed the icon in the binary through `include_bytes!` macro and use `image::load_from_memory`
        let image = image::load_from_memory(&data).ok()?.into_rgba8();
        let (width, height) = image.dimensions();
        let rgba = image.into_raw();
        (rgba, width, height)
    };
    Icon::from_rgba(icon_rgba, icon_width, icon_height).ok()
}

pub fn load_icon_sync(asset: &Asset) -> Option<Icon> {
    Runtime::new().unwrap().block_on(load_icon(asset))
}

pub fn load_icon_sync_inner(asset: &Asset) -> Option<Icon> {
    block_in_place(move || Handle::current().block_on(load_icon(asset)))
}
