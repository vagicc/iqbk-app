//! 书籍列表页：`/books`
//!
//! 首页只展示 8 本书，想看全部就来这里。
//! 本页演示“分类筛选 + 分批显示”的组合写法：
//! 1. 先按分类过滤出 `books`；
//! 2. 桌面/Web 按页切片，移动端逐批追加展示；
//! 3. 页码用 `Signal` 保存，变化后自动重新渲染。

use dioxus::prelude::*;

#[cfg(not(feature = "mobile"))]
use crate::components::Pagination;
#[cfg(feature = "mobile")]
use crate::components::{mobile_visible_count, MobileLoadMore};
use crate::components::{BookCard, EmptyState};
use crate::models::Book;
use crate::route::Route;
use crate::state::use_store;

/// 每页显示多少本书。
const BOOKS_PER_PAGE: usize = 18;

/// 书籍列表页。
#[component]
pub fn BookList() -> Element {
    let store = use_store();

    // 当前选中的分类（Hook 必须写在组件顶部，不能放进 if 里）
    let mut selected_category = use_signal(|| "全部".to_string());
    // 当前页码/已加载批次数，从 1 开始
    let mut page = use_signal(|| 1usize);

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
    let current_category = selected_category.read().clone();

    // 按分类过滤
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

    let total = books.len();
    // 向上取整：19 本书每批 18 本 -> 2 批
    let total_pages = total.div_ceil(BOOKS_PER_PAGE);
    // 分类变化或列表较短时，避免页码超出可用范围
    let page_now = page().min(total_pages.max(1));
    #[cfg(feature = "mobile")]
    let list_count = format!("共 {total} 本，继续向下滚动加载");
    #[cfg(not(feature = "mobile"))]
    let list_count = format!("共 {total} 本，每页 {BOOKS_PER_PAGE} 本");

    // 移动端保留前面已经展示的条目，再追加下一批。
    #[cfg(feature = "mobile")]
    let visible_books: Vec<Book> = books
        .iter()
        .take(mobile_visible_count(page_now, total, BOOKS_PER_PAGE))
        .cloned()
        .collect();
    #[cfg(not(feature = "mobile"))]
    let visible_books: Vec<Book> = books
        .iter()
        .skip((page_now - 1) * BOOKS_PER_PAGE)
        .take(BOOKS_PER_PAGE)
        .cloned()
        .collect();

    #[cfg(feature = "mobile")]
    let load_more = rsx! { MobileLoadMore { page, total: total_pages } };
    #[cfg(not(feature = "mobile"))]
    let load_more = rsx! { Pagination { page, total: total_pages } };

    rsx! {
        document::Title { "全部书籍 · IQBK" }

        section { class: "container section",
            nav { class: "breadcrumb",
                Link { to: Route::Home {}, "首页" }
                span { class: "sep", "/" }
                span { "书籍" }
            }

            div { class: "section-head",
                h2 { "全部书籍" }
                p { class: "muted", "{list_count}" }
            }

            // 分类筛选
            div { class: "chips",
                for name in categories {
                    button {
                        class: if current_category == name { "chip chip-active" } else { "chip" },
                        onclick: move |_| {
                            selected_category.set(name.clone());
                            // 换分类后回到第 1 页
                            page.set(1);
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
                {load_more}

                div { class: "center",
                    Link { to: Route::Home {}, class: "btn btn-ghost btn-sm", "← 返回首页" }
                }
            }
        }
    }
}
