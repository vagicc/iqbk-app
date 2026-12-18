//! 注册接口预留页：认证 API 尚未实现前不接收个人信息。

use dioxus::prelude::*;

use crate::route::Route;

/// 注册功能占位页。
#[component]
pub fn Register() -> Element {
    rsx! {
        document::Title { "注册 · IQBK" }
        section { class: "container section",
            div { class: "auth-card",
                h1 { class: "form-title", "注册功能暂未开放" }
                p { class: "muted",
                    "本阶段尚未接入用户认证服务，因此不会收集或保存用户名、密码。"
                }
                div { class: "form-actions center",
                    Link { to: Route::Home {}, class: "btn btn-primary", "返回首页" }
                    Link { to: Route::Login {}, class: "btn btn-ghost", "登录说明" }
                }
            }
        }
    }
}
