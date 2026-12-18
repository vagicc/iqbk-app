//! 登录接口预留页：认证 API 尚未实现前不处理凭据。

use dioxus::prelude::*;

use crate::route::Route;

/// 登录功能占位页。
#[component]
pub fn Login() -> Element {
    rsx! {
        document::Title { "登录 · IQBK" }
        section { class: "container section",
            div { class: "auth-card",
                h1 { class: "form-title", "登录功能暂未开放" }
                p { class: "muted",
                    "当前版本只接入书籍、文章和评论的读取 API。认证接口完成后，才能安全地登录并进行内容写入。"
                }
                div { class: "form-actions center",
                    Link { to: Route::Home {}, class: "btn btn-primary", "返回首页" }
                    Link { to: Route::Register {}, class: "btn btn-ghost", "注册说明" }
                }
            }
        }
    }
}
