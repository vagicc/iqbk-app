//! 联系本站页面：`/contact`
//!
//! 首页页脚“联系本站”点进来就是这里。
//! 纯静态页面，用来演示“新增一个页面”的最小写法。

use dioxus::prelude::*;

use crate::route::Route;

/// 联系本站。
#[component]
pub fn Contact() -> Element {
    rsx! {
        document::Title { "联系本站 · IQBK" }

        section { class: "container section",
            nav { class: "breadcrumb",
                Link { to: Route::Home {}, "首页" }
                span { class: "sep", "/" }
                span { "联系本站" }
            }

            div { class: "section-head",
                div {
                    h2 { "联系本站" }
                    p { class: "muted", "有问题、建议或想投稿，欢迎通过下面的方式找到我们。" }
                }
            }

            div { class: "contact-grid",
                div { class: "contact-card",
                    p { class: "contact-label", "EMAIL" }
                    h3 { "邮件" }
                    p { class: "muted", "项目相关的问题优先走邮件，一般会在一两天内回复。" }
                    p { class: "contact-value",
                        a { href: "mailto:luck@xust.net", "luck@xust.net" }
                    }
                }

                div { class: "contact-card",
                    p { class: "contact-label", "GITHUB" }
                    h3 { "代码仓库" }
                    p { class: "muted", "想看看源码、提交 Issue 或 Pull Request？" }
                    p { class: "contact-value",
                        a { href: "https://github.com", target: "_blank", "github.com/iqbk" }
                    }
                }

                div { class: "contact-card",
                    p { class: "contact-label", "WECHAT" }
                    h3 { "公众号" }
                    p { class: "muted", "搜索「IQBK 智慧积木」，或访问 iqbk.com 获取更新和读书笔记。" }
                    p { class: "contact-value", "IQBK 智慧积木 · iqbk.com" }
                }
            }

            p { class: "contact-note",
                "说明：本站前端使用 Rust + Dioxus，书籍、文章和评论由独立 API 服务读取。\
                 登录、注册及内容写入接口尚未开放。"
            }
        }
    }
}
