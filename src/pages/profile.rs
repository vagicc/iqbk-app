//! 个人中心预留页：当前尚未接入用户认证 API。

use dioxus::prelude::*;

use crate::route::Route;

/// 个人中心占位页。
#[component]
pub fn Profile() -> Element {
    rsx! {
        document::Title { "个人中心 · IQBK" }
        section { class: "container section",
            div { class: "auth-card",
                h1 { class: "form-title", "个人中心暂未开放" }
                p { class: "muted",
                    "个人文章和评论需要用户身份。登录接口完成后再开放个人中心，当前不会使用演示账号伪装认证。"
                }
                div { class: "form-actions center",
                    Link { to: Route::Login {}, class: "btn btn-primary", "登录说明" }
                    Link { to: Route::Home {}, class: "btn btn-ghost", "返回首页" }
                }
            }
        }
    }
}
