//! 书籍详情页：`/books/:id`
//!
//! 路由里的 `:id` 会作为 props 传进组件，所以函数参数必须叫 `id`，类型是 `i32`。

use dioxus::prelude::*;

use crate::components::{CommentSection, EmptyState};
use crate::models::{Book, CommentTarget};
use crate::route::Route;
use crate::state::use_store;

/// 书籍详情页。
#[component]
pub fn BookDetail(id: i32) -> Element {
    let store = use_store();

    // 根据 URL 里的 id 查书。
    // `find_book` 返回 Option<Book>：找到是 Some，找不到是 None。
    let book = store.read().find_book(id);

    // `let ... else` 是 Rust 的语法：
    // 如果 book 是 None，就执行 else 里的代码并提前 return。
    let Some(book) = book else {
        return rsx! {
            document::Title { "未找到书籍 · IQBK" }
            section { class: "container section",
                EmptyState { title: "没有找到这本书", hint: "它可能已被移除，或者链接有误。" }
                div { class: "center",
                    Link { to: Route::Home {}, class: "btn btn-ghost", "返回首页" }
                }
            }
        };
    };

    // 章节列表
    let chapters = store.read().chapters_of(book.id);

    // 同类推荐：同分类、排除自己，最多 3 本
    let related: Vec<Book> = store
        .read()
        .books
        .iter()
        .filter(|item| item.id != book.id && item.category == book.category)
        .take(3)
        .cloned()
        .collect();

    // 提前算好一些展示用的字符串，避免在 rsx! 里写太长的表达式
    let cover_class = format!("book-cover book-cover-lg cover-{}", book.id % 4);
    let publisher = book
        .publisher
        .clone()
        .unwrap_or_else(|| "未知出版社".to_string());
    let description = book
        .description
        .clone()
        .unwrap_or_else(|| "这本书还没有简介。".to_string());
    let finish_text = if book.finish {
        "已完结"
    } else {
        "连载中"
    };

    // 阅读按钮组提前算好：有章节才能“开始阅读”
    let read_actions = if let Some(first) = chapters.first() {
        rsx! {
            Link {
                to: Route::ChapterDetail { book_id: book.id, chapter_id: first.id },
                class: "btn btn-primary",
                "开始阅读"
            }
            a { class: "btn btn-ghost", href: "#chapters", "查看目录" }
        }
    } else {
        rsx! {
            span { class: "btn btn-ghost btn-disabled", "暂无章节" }
        }
    };

    rsx! {
        document::Title { "{book.name} · IQBK" }

        section { class: "container section",
            // 面包屑导航
            nav { class: "breadcrumb",
                Link { to: Route::Home {}, "首页" }
                span { class: "sep", "/" }
                Link { to: Route::BookList {}, "书籍" }
                span { class: "sep", "/" }
                span { "{book.name}" }
            }

            div { class: "detail-layout",
                // ============ 左侧主内容 ============
                div { class: "detail-main",
                    div { class: "book-hero",
                        // 封面（演示项目用 CSS 渐变生成，不依赖图片）
                        div { class: "{cover_class}",
                            span { class: "cover-category", "{book.category_text()}" }
                            span { class: "cover-title", "{book.name}" }
                            span { class: "cover-author", "{book.author_text()}" }
                        }

                        div { class: "book-info",
                            div { class: "tag-row",
                                span { class: "tag", "{book.category_text()}" }
                                span { class: "tag tag-ok", "{finish_text}" }
                            }
                            h1 { class: "detail-title", "{book.name}" }
                            p { class: "book-author",
                                "{book.author_text()}"
                                span { class: "sep", "·" }
                                "{publisher}"
                            }
                            p { class: "book-desc", "{description}" }

                            div { class: "detail-meta",
                                div { class: "meta-item",
                                    span { class: "meta-label", "定价" }
                                    strong { "{book.price_text()}" }
                                }
                                div { class: "meta-item",
                                    span { class: "meta-label", "收藏" }
                                    strong { "{book.collect}" }
                                }
                                div { class: "meta-item",
                                    span { class: "meta-label", "章节" }
                                    strong { "{chapters.len()}" }
                                }
                            }

                            // 阅读入口：有章节时可以直接从第一章开始读
                            div { class: "book-actions", {read_actions} }
                        }
                    }

                    // 目录
                    section { class: "panel", id: "chapters",
                        div { class: "section-head",
                            h2 { "目录" }
                            span { class: "count-pill", "{chapters.len()}" }
                        }

                        if chapters.is_empty() {
                            p { class: "muted", "这本书暂时还没有发布章节。" }
                        } else {
                            ol { class: "chapter-list",
                                // enumerate() 同时拿到下标和元素，下标从 0 开始
                                for (index, chapter) in chapters.iter().enumerate() {
                                    li { class: "chapter-item", key: "{chapter.id}",
                                        // 整个章节行都是链接，点击进入章节阅读页
                                        Link {
                                            to: Route::ChapterDetail {
                                                book_id: book.id,
                                                chapter_id: chapter.id,
                                            },
                                            class: "chapter-link",
                                            span { class: "chapter-index", "{index + 1}" }
                                            span { class: "chapter-title", "{chapter.title}" }
                                            span { class: "muted chapter-visit", "{chapter.visit} 次阅读" }
                                            span { class: "chapter-arrow", "阅读 →" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 评论区（复用组件）
                    CommentSection { target: CommentTarget::Book(book.id) }
                }

                // ============ 右侧侧边栏（手机上会移到下方） ============
                aside { class: "detail-aside",
                    div { class: "panel",
                        h3 { class: "panel-title", "同类推荐" }
                        if related.is_empty() {
                            p { class: "muted", "暂无推荐" }
                        } else {
                            ul { class: "mini-list",
                                for item in related {
                                    li { key: "{item.id}",
                                        Link { to: Route::BookDetail { id: item.id }, class: "mini-title", "{item.name}" }
                                        span { class: "muted", "{item.author_text()}" }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "panel",
                        h3 { class: "panel-title", "书籍信息" }
                        dl { class: "fact-list",
                            dt { "出版社" }
                            dd { "{publisher}" }
                            dt { "分类" }
                            dd { "{book.category_text()}" }
                            dt { "定价" }
                            dd { "{book.price_text()}" }
                            dt { "状态" }
                            dd { "{finish_text}" }
                            dt { "收藏" }
                            dd { "{book.collect} 次" }
                        }
                    }
                }
            }
        }
    }
}
