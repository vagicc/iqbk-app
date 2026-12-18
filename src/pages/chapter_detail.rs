//! 章节阅读页：`/books/:book_id/chapters/:chapter_id`
//!
//! 书籍详情页的目录点击后进入这里。
//! 页面结构：面包屑 + 正文 + 上一章 / 下一章 + 右侧目录。
//!
//! 注意：路由里的两个动态参数名（`book_id`、`chapter_id`）
//! 必须和组件函数参数名一模一样，否则 Dioxus 编译时会报错。

use dioxus::prelude::*;

use super::chapter_text::split_into_paragraphs;
use crate::components::EmptyState;
use crate::models::format_timestamp;
use crate::route::Route;
use crate::state::use_store;

/// 章节阅读页。
#[component]
pub fn ChapterDetail(book_id: i32, chapter_id: i32) -> Element {
    let store = use_store();

    // 路由切换章节时，WebView 会保留旧页面的滚动位置；新章节渲染后主动回到页首。
    use_effect(use_reactive!(|(chapter_id,)| {
        let _ = chapter_id;
        #[cfg(not(target_arch = "wasm32"))]
        document::eval(
            "window.scrollTo(0, 0); \
             document.documentElement.scrollTop = 0; \
             document.body.scrollTop = 0;",
        );
    }));

    // 书籍和章节目录来自 bootstrap；章节正文按需向 API 读取。
    let book = store.read().find_book(book_id);
    let chapter_resource = use_resource(use_reactive!(|(chapter_id,)| async move {
        crate::api::chapter(chapter_id).await
    }));
    let chapter_result = chapter_resource.read().clone();
    let chapter = match chapter_result {
        None => {
            return rsx! {
                document::Title { "章节加载中 · IQBK" }
                section { class: "container section",
                    p { class: "muted", "正在加载章节正文……" }
                }
            };
        }
        Some(Err(error)) => {
            return rsx! {
                document::Title { "章节加载失败 · IQBK" }
                section { class: "container section",
                    EmptyState { title: "无法加载这个章节", hint: "{error}" }
                    div { class: "center",
                        Link { to: Route::BookDetail { id: book_id }, class: "btn btn-ghost", "返回书籍目录" }
                    }
                }
            };
        }
        Some(Ok(chapter)) => chapter,
    };

    // 书籍必须存在，且章节必须属于该书。
    let Some(book) = book else {
        return rsx! {
            document::Title { "未找到章节 · IQBK" }
            section { class: "container section",
                EmptyState { title: "没有找到这本书", hint: "它可能已被删除，或者链接有误。" }
                div { class: "center",
                    Link { to: Route::BookList {}, class: "btn btn-ghost", "去书籍列表" }
                }
            }
        };
    };
    if chapter.book_id != book.id {
        return rsx! {
            document::Title { "未找到章节 · IQBK" }
            section { class: "container section",
                EmptyState { title: "章节不属于这本书", hint: "请从书籍详情页重新选择章节。" }
                div { class: "center",
                    Link { to: Route::BookDetail { id: book.id }, class: "btn btn-ghost", "返回书籍目录" }
                }
            }
        };
    }

    // 本书的全部章节（用于右侧目录）
    let chapters = store.read().chapters_of(book.id);
    // 当前章节是第几章（从 1 开始）
    let chapter_no = chapters
        .iter()
        .position(|item| item.id == chapter.id)
        .map(|index| index + 1)
        .unwrap_or(1);

    // 上一章 / 下一章：字段里存的是 ID，这里换成完整的章节对象
    let prev = chapter
        .previous
        .and_then(|id| store.read().find_chapter(id));
    let next = chapter.next.and_then(|id| store.read().find_chapter(id));

    // 空行作为段落边界；保留段落内部的换行，样式会负责将其显示出来。
    let paragraphs = split_into_paragraphs(&chapter.content);

    // 上一章 / 下一章按钮：提前算好，避免在 rsx! 里写复杂的条件分支
    let prev_nav = if let Some(item) = &prev {
        rsx! {
            Link {
                to: Route::ChapterDetail { book_id: book.id, chapter_id: item.id },
                class: "chapter-nav-btn",
                "← 上一章：{item.title}"
            }

        }
    } else {
        rsx! {
            span { class: "chapter-nav-btn chapter-nav-disabled", "已是第一章" }
        }
    };

    let next_nav = if let Some(item) = &next {
        rsx! {
            Link {
                to: Route::ChapterDetail { book_id: book.id, chapter_id: item.id },
                class: "chapter-nav-btn chapter-nav-right",
                "下一章：{item.title} →"
            }
        }
    } else {
        rsx! {
            span { class: "chapter-nav-btn chapter-nav-disabled chapter-nav-right", "已是最后一章" }
        }
    };

    rsx! {
        document::Title { "{chapter.title} · {book.name} · IQBK" }

        section { class: "container section",
            nav { class: "breadcrumb",
                Link { to: Route::Home {}, "首页" }
                span { class: "sep", "/" }
                Link { to: Route::BookList {}, "书籍" }
                span { class: "sep", "/" }
                Link { to: Route::BookDetail { id: book.id }, "{book.name}" }
                span { class: "sep", "/" }
                span { "{chapter.title}" }
            }

            div { class: "detail-layout",
                // ============ 左侧：正文 ============
                div { class: "detail-main",
                    article { class: "chapter-article",
                        div { class: "tag-row",
                            span { class: "tag", "{book.category_text()}" }
                            span { class: "tag tag-plain", "第 {chapter_no} 章 / 共 {chapters.len()} 章" }
                        }
                        h1 { class: "chapter-heading", "{chapter.title}" }

                        div { class: "chapter-meta",
                            span { "作者：{chapter.author.clone().unwrap_or_else(|| book.author_text())}" }
                            span { class: "sep", "·" }
                            span { "{chapter.visit} 次阅读" }
                            span { class: "sep", "·" }
                            span { "更新于 {format_timestamp(chapter.last_time)}" }
                        }

                        div { class: "article-body chapter-body",
                            for (index, paragraph) in paragraphs.iter().enumerate() {
                                p { key: "{index}",
                                    span { class: "chapter-paragraph-indent" }
                                    "{paragraph}"
                                }
                            }
                        }
                    }

                    // 上一章 / 目录 / 下一章
                    nav { class: "chapter-nav",
                        {prev_nav}

                        Link {
                            to: Route::BookDetail { id: book.id },
                            class: "chapter-nav-btn chapter-nav-center",
                            "返回目录"
                        }

                        {next_nav}
                    }
                }

                // ============ 右侧：目录与书籍信息 ============
                aside { class: "detail-aside",
                    div { class: "panel",
                        h3 { class: "panel-title", "目录" }
                        ol { class: "chapter-list",
                            for (index, item) in chapters.iter().enumerate() {
                                li { key: "{item.id}",
                                    Link {
                                        to: Route::ChapterDetail { book_id: book.id, chapter_id: item.id },
                                        class: if item.id == chapter.id {
                                            "chapter-item chapter-item-active"
                                        } else {
                                            "chapter-item"
                                        },
                                        span { class: "chapter-index", "{index + 1}" }
                                        span { class: "chapter-title", "{item.title}" }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "panel",
                        h3 { class: "panel-title", "书籍信息" }
                        dl { class: "fact-list",
                            dt { "书名" }
                            dd { "{book.name}" }
                            dt { "作者" }
                            dd { "{book.author_text()}" }
                            dt { "分类" }
                            dd { "{book.category_text()}" }
                            dt { "章节" }
                            dd { "共 {chapters.len()} 章" }
                        }
                        Link {
                            to: Route::BookDetail { id: book.id },
                            class: "btn btn-ghost btn-sm btn-block",
                            "查看书籍详情"
                        }
                    }
                }
            }
        }
    }
}
