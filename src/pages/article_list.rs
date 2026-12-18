//! 文章列表页：`/articles`
//!
//! 与书籍列表页结构几乎相同：分类筛选后，桌面/Web 分页，移动端滚动追加。
//! 文章列表用横向卡片（[`ArticleCard`]），书籍列表用网格卡片。

use dioxus::prelude::*;

#[cfg(not(feature = "mobile"))]
use crate::components::Pagination;
#[cfg(feature = "mobile")]
use crate::components::{mobile_visible_count, MobileLoadMore};
use crate::components::{ArticleCard, EmptyState};
use crate::models::Article;
use crate::route::Route;
use crate::state::{use_is_logged_in, use_store};

/// 每页显示多少篇文章。
const ARTICLES_PER_PAGE: usize = 38;

/// 文章列表页。
#[component]
pub fn ArticleList() -> Element {
    let store = use_store();
    // 未登录时不显示“写文章”入口
    let logged_in = use_is_logged_in();

    let mut selected_category = use_signal(|| "全部".to_string());
    // 桌面/Web 当前页；移动端为已显示批次数。
    let mut page = use_signal(|| 1usize);

    let categories: Vec<String> = std::iter::once("全部".to_string())
        .chain(
            store
                .read()
                .article_categories
                .iter()
                .filter(|category| category.as_str() != "全部")
                .cloned(),
        )
        .collect();
    let current_category = selected_category.read().clone();

    let articles: Vec<Article> = store
        .read()
        .articles
        .iter()
        .filter(|article| {
            current_category == "全部"
                || article.category.as_deref() == Some(current_category.as_str())
        })
        .cloned()
        .collect();

    let total = articles.len();
    let total_pages = total.div_ceil(ARTICLES_PER_PAGE);
    let page_now = page().min(total_pages.max(1));
    #[cfg(feature = "mobile")]
    let list_count = format!("共 {total} 篇，继续向下滚动加载");
    #[cfg(not(feature = "mobile"))]
    let list_count = format!("共 {total} 篇，每页 {ARTICLES_PER_PAGE} 篇");

    // 移动端用 take 保留旧条目并显示新一批，桌面/Web 仍只显示当前页。
    #[cfg(feature = "mobile")]
    let visible_articles: Vec<Article> = articles
        .iter()
        .take(mobile_visible_count(page_now, total, ARTICLES_PER_PAGE))
        .cloned()
        .collect();
    #[cfg(not(feature = "mobile"))]
    let visible_articles: Vec<Article> = articles
        .iter()
        .skip((page_now - 1) * ARTICLES_PER_PAGE)
        .take(ARTICLES_PER_PAGE)
        .cloned()
        .collect();

    #[cfg(feature = "mobile")]
    let load_more = rsx! { MobileLoadMore { page, total: total_pages } };
    #[cfg(not(feature = "mobile"))]
    let load_more = rsx! { Pagination { page, total: total_pages } };

    rsx! {
        document::Title { "全部文章 · IQBK" }

        section { class: "container section",
            nav { class: "breadcrumb",
                Link { to: Route::Home {}, "首页" }
                span { class: "sep", "/" }
                span { "文章" }
            }

            div { class: "section-head",
                h2 { "全部文章" }
                if logged_in {
                    Link { to: Route::ArticleNew {}, class: "btn btn-primary btn-sm", "写一篇文章" }
                } else {
                    p { class: "muted", "认证和文章发布功能暂未开放" }
                }
            }

            div { class: "chips",
                for name in categories {
                    button {
                        class: if current_category == name { "chip chip-active" } else { "chip" },
                        onclick: move |_| {
                            selected_category.set(name.clone());
                            page.set(1);
                        },
                        "{name}"
                    }
                }
            }

            p { class: "muted list-count", "{list_count}" }

            if articles.is_empty() {
                EmptyState { title: "这个分类下还没有文章", hint: "换一个分类看看吧" }
            } else {
                div { class: "article-list",
                    for article in visible_articles {
                        ArticleCard { article }
                    }
                }
                {load_more}

                div { class: "center",
                    Link { to: Route::Home {}, class: "btn btn-ghost btn-sm", "← 返回首页" }
                }
            }
        }
    }
}
