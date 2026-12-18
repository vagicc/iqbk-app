//! 文章卡片：首页文章列表里的一行。

use dioxus::prelude::*;

use crate::models::Article;
use crate::route::Route;

/// 文章卡片组件。
#[component]
pub fn ArticleCard(article: Article) -> Element {
    rsx! {
        Link { to: Route::ArticleDetail { id: article.id }, class: "article-card",
            div { class: "article-card-main",
                div { class: "article-card-head",
                    span { class: "tag", "{article.category_text()}" }
                    span { class: "muted", "{article.create_text()}" }
                }
                h3 { class: "article-card-title", "{article.title}" }
                p { class: "article-card-summary", "{article.summary_text()}" }
                div { class: "article-card-foot",
                    span { class: "muted", "作者：{article.author_text()}" }
                    span { class: "muted", "{article.visit} 次阅读 · {article.collect} 次收藏" }
                }
            }
            // 右侧的“阅读全文”提示，在手机屏幕上会隐藏（见 CSS）
            span { class: "article-card-arrow", "阅读全文 →" }
        }
    }
}
