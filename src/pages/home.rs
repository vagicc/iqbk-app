//! 首页：展示书籍和文章。
//!
//! 这个页面演示了 Dioxus 中最常见的三件事：
//! * 从全局状态里读取列表数据；
//! * 用 `for` 循环渲染列表；
//! * 用 `Signal` 保存“当前选中的分类”，并在点击时更新。
//!
//! 首页只做“精选展示”：书籍 15 本（电脑大屏刚好铺满三行）、文章 18 条，
//! 每块列表底部都有“查看更多”入口。

use dioxus::prelude::*;

use crate::components::{ArticleCard, BookCard, EmptyState};
use crate::models::Book;
use crate::route::Route;
use crate::state::{use_is_logged_in, use_store};

/// 首页展示多少本书（大屏 5 列 × 3 行，刚好铺满一屏）。
const HOME_BOOKS: usize = 15;
/// 首页展示多少篇文章。
const HOME_ARTICLES: usize = 18;

/// 首页组件。
#[component]
pub fn Home() -> Element {
    let store = use_store();
    let logged_in = use_is_logged_in();

    // 当前选中的书籍分类，默认“全部”。
    // `use_signal` 是 Hook，必须在组件顶部无条件调用。
    let mut selected_category = use_signal(|| "全部".to_string());

    // 统计数据：书籍数、文章数、评论数。
    let (book_count, article_count, comment_count) = store.read().stats();

    // 分类由后端读取数据库；“全部”是前端提供的无筛选选项。
    let categories: Vec<String> = std::iter::once("全部".to_string())
        .chain(
            store
                .read()
                .book_categories
                .iter()
                .filter(|category| category.as_str() != "全部")
                .cloned(),
        )
        .collect();

    // 读取出当前分类的字符串值。
    // 注意：`.clone()` 之后就不再持有读锁，后面才能安全地写 Signal。
    let current_category = selected_category.read().clone();

    // 按分类过滤书籍。
    let books: Vec<Book> = store
        .read()
        .books
        .iter()
        .filter(|book| {
            current_category == "全部"
                || book.category.as_deref() == Some(current_category.as_str())
        })
        .cloned()
        .collect();

    // 首页取前 15 本，其余去书籍列表页看
    let visible_books: Vec<Book> = books.iter().take(HOME_BOOKS).cloned().collect();

    // 后端按创建时间倒序返回文章，首页只展示前 18 条。
    let articles = store.read().articles.clone();
    let visible_articles: Vec<_> = articles.iter().take(HOME_ARTICLES).cloned().collect();

    rsx! {
        // 设置浏览器标签页标题（只在 Web 端生效）
        document::Title { "IQBK 智慧积木 · iqbk.com" }

        // ================= 顶部介绍区 =================
        section { class: "hero",
            div { class: "container hero-inner",
                div { class: "hero-text",
                    p { class: "eyebrow", "READ · THINK · SHARE" }
                    h1 { "把读过的好书，讲给更多人听" }
                    p { class: "hero-desc",
                        "IQBK 智慧积木（iqbk.com）是一个用 Rust + Dioxus 构建的示例项目。\
                         这里有书、有文章、有评论，也有一份可以带走的跨平台开发经验。"
                    }
                    div { class: "hero-actions",
                        Link { to: Route::BookList {}, class: "btn btn-primary", "浏览书籍" }
                        // 只有登录后才显示“写一篇文章”
                        if logged_in {
                            Link { to: Route::ArticleNew {}, class: "btn btn-ghost", "写一篇文章" }
                        }
                    }
                    div { class: "hero-stats",
                        div { class: "stat",
                            strong { "{book_count}" }
                            span { "本书" }
                        }
                        div { class: "stat",
                            strong { "{article_count}" }
                            span { "篇文章" }
                        }
                        div { class: "stat",
                            strong { "{comment_count}" }
                            span { "条评论" }
                        }
                    }
                }

                // 右侧的装饰卡片：纯 CSS 绘制，不依赖图片资源
                div { class: "hero-card",
                    p { class: "hero-card-label", "今日一句" }
                    p { class: "hero-quote", "“读书不是为了雄辩和驳斥，也不是为了轻信和盲从，而是为了思考和权衡。”" }
                    p { class: "hero-card-from", "—— 培根" }
                }
            }
        }

        // ================= 书籍区 =================
        section { class: "section container", id: "books",
            div { class: "section-head",
                div {
                    h2 { "书籍" }
                    p { class: "muted", "共 {book_count} 本，这里精选 {visible_books.len()} 本" }
                }
            }

            // 分类筛选按钮
            div { class: "chips",
                for name in categories {
                    button {
                        class: if current_category == name { "chip chip-active" } else { "chip" },
                        onclick: move |_| {
                            selected_category.set(name.clone());
                        },
                        "{name}"
                    }
                }
            }

            if books.is_empty() {
                EmptyState { title: "这个分类下还没有书", hint: "换一个分类看看吧" }
            } else {
                div { class: "book-grid",
                    for book in visible_books {
                        BookCard { book }
                    }
                }
                // 列表底部的“查看更多书籍”
                div { class: "section-more",
                    Link { to: Route::BookList {}, class: "btn btn-ghost", "查看更多书籍 →" }
                }
            }
        }

        // ================= 文章区 =================
        section { class: "section container", id: "articles",
            div { class: "section-head",
                div {
                    h2 { "最新文章" }
                    p { class: "muted", "共 {article_count} 篇，这里显示最新 {visible_articles.len()} 篇" }
                }
            }

            div { class: "article-list",
                for article in visible_articles {
                    ArticleCard { article }
                }
            }

            // 文章列表底部进入文章列表页
            div { class: "section-more",
                Link { to: Route::ArticleList {}, class: "btn btn-ghost", "查看更多文章 →" }
            }
        }
    }
}
