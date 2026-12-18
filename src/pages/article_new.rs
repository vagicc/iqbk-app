//! 发表文章预留页：认证和文章写入 API 尚未开放。

use dioxus::prelude::*;

use crate::route::Route;

/// 发表文章占位页。
#[component]
pub fn ArticleNew() -> Element {
    rsx! {
        document::Title { "发表文章 · IQBK" }
        section { class: "container section",
            div { class: "auth-card",
                h1 { class: "form-title", "发表文章功能暂未开放" }
                p { class: "muted",
                    "文章读取已连接后端。为避免未认证写入，登录和文章发布接口完成前暂不开放提交。"
                }
                div { class: "form-actions center",
                    Link { to: Route::Login {}, class: "btn btn-primary", "登录说明" }
                    Link { to: Route::Home {}, class: "btn btn-ghost", "返回首页" }
                }
            }
        }
    }
}
