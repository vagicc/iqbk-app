//! 书籍卡片：首页书籍网格里的一格。

use dioxus::prelude::*;

use crate::models::Book;
use crate::route::Route;

/// 书籍卡片组件。
///
/// # props（属性）
///
/// * `book`：要展示的书。注意这里传的是 `Book` 本身（拥有所有权），
///   不是引用。Dioxus 的 props 需要能被克隆和比较，所以模型都实现了 `Clone + PartialEq`。
#[component]
pub fn BookCard(book: Book) -> Element {
    // 根据 id 选一个封面配色（0~4），让列表看起来不那么单调。
    // `%` 是取余运算。
    let cover_class = format!("book-cover cover-{}", book.id % 5);

    // 书名太长时，CSS 会负责截断显示。
    rsx! {
        Link { to: Route::BookDetail { id: book.id }, class: "book-card",
            div { class: "{cover_class}",
                span { class: "cover-category", "{book.category_text()}" }
                span { class: "cover-title", "{book.name}" }
                span { class: "cover-author", "{book.author_text()}" }
            }
            div { class: "book-card-body",
                h3 { class: "book-card-title", "{book.name}" }
                p { class: "book-card-author", "{book.author_text()}" }
                div { class: "book-card-meta",
                    span { class: "price", "{book.price_text()}" }
                    span { class: "muted", "{book.collect} 人收藏" }
                }
            }
        }
    }
}
