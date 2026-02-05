
use dioxus::desktop::{muda::dpi::Size, use_window, LogicalSize};
use dioxus::prelude::*;

const CONTROLS_HEIGHT: f64 = 41.0;
const ITEM_HEIGHT: f64 = 42.0;
const MAX_ITEMS: u8 = 12;

const BUTTON_BASE_CLASS: &str = "inline p-1 m-1 border-gray-500 border-b border-dashed";

#[component]
pub fn PartyVan() -> Element {
    let mut item_count = use_signal(|| 0 as u8);
    
    // Add/remove logic
    let mut add_item = move || {
        let cnt = item_count();
        if cnt < MAX_ITEMS {
            item_count.set(cnt + 1);
        }
    };
    let mut remove_item = move || {
        let cnt = item_count();
        if cnt > 0 {
            item_count.set(cnt - 1);
        }
    };

    // Add button styling
    let can_add = use_memo(move || {
        item_count() < MAX_ITEMS
    });
    let add_button_class = use_memo(move || {
        let mut class = BUTTON_BASE_CLASS.to_string();
        if can_add() {
            class = format!("{class} hover:border-solid")
        }
        class
    });
    // Remove button styling
    let can_remove = use_memo(move || {
        item_count() > 0
    });
    let remove_button_class = use_memo(move || {
        let mut class = BUTTON_BASE_CLASS.to_string();
        if can_remove() {
            class = format!("{class} hover:border-solid")
        }
        class
    });
    
    // Calculate window size
    let window_size = use_memo(move || {
        Size::Logical(LogicalSize {
            width: 600.0,
            height: CONTROLS_HEIGHT + (ITEM_HEIGHT * item_count() as f64),
        })
    });

    // Set window size
    use_effect(move || {
        use_window().set_inner_size(window_size());
    });

    rsx! {
        div {
            id: "app-content",
            div {
                class: "overflow-hidden",
                button {
                    class: add_button_class(),
                    disabled: !can_add(),
                    onclick: move |_| {
                        add_item();
                    },
                    "Add"
                }
                button {
                    class: remove_button_class(),
                    disabled: !can_remove(),
                    onclick: move |_| {
                        remove_item();
                    },
                    "Remove"
                }
            }
            ul {
                for i in 0..item_count() {
                    li {
                        class: "border-1 border-solid border-gray-500 p-2",
                        "Item {i + 1}"
                    }
                }
            }
        }
    }
}
