mod components;
mod io;
mod utils;

use dioxus::desktop::Config;
use dioxus::prelude::*;

use crate::io::start_server;
use crate::utils::window::window_builder;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let handler = start_server().await?;
    let _ = handler;

    dioxus::LaunchBuilder::new()
        .with_cfg(Config::new().with_window(window_builder()))
        .launch(App);

    Ok(())
}

#[component]
fn App() -> Element {
    rsx! {
        document::Title { "PartyVan" }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        components::PartyVan { }
    }
}
