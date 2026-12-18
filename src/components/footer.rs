//! 页面底部。

use dioxus::prelude::*;

use crate::route::Route;

/// 页脚组件。
///
/// 它没有 props，所以调用时直接写 `Footer {}`。
#[component]
pub fn Footer() -> Element {
    rsx! {
        footer { class: "site-footer",
            div { class: "container footer-inner",
                p { "IQBK 智慧积木 · iqbk.com" }
                Link { to: Route::Contact {}, class: "footer-link", "联系本站" }
            }
        }
    }
}
