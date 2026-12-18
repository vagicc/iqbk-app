//! 空状态提示：列表没有数据时显示。

use dioxus::prelude::*;

/// 空状态组件。
///
/// `#[props(default)]` 表示这个属性可以不传，不传时使用 `Default::default()`，
/// 对 `String` 来说就是空字符串。
#[component]
pub fn EmptyState(title: String, #[props(default)] hint: String) -> Element {
    rsx! {
        div { class: "empty-state",
            div { class: "empty-mark", "空" }
            p { class: "empty-title", "{title}" }
            if !hint.is_empty() {
                p { class: "muted", "{hint}" }
            }
        }
    }
}
