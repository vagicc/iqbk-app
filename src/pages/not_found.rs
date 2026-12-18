//! 404 页面：当路由匹配不到任何页面时显示。
//!
//! 路由定义中的 `#[route("/:..segments")]` 表示“匹配剩下的所有路径”，
//! 例如 `/abc/def` 会把 `["abc", "def"]` 传给 `segments`。

use dioxus::prelude::*;

use crate::components::EmptyState;
use crate::route::Route;

/// 404 页面。
#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    // 把路径片段用 `/` 拼起来，显示给用户
    let path = format!("/{}", segments.join("/"));

    rsx! {
        document::Title { "页面不存在 · IQBK" }
        section { class: "container section",
            EmptyState { title: "页面不存在", hint: "你访问的地址是：{path}" }
            div { class: "center",
                Link { to: Route::Home {}, class: "btn btn-primary", "返回首页" }
            }
        }
    }
}
