//! # 通用组件（components）
//!
//! 组件 = 可复用的界面片段。
//! 在 Dioxus 里，一个标了 `#[component]` 的函数就是一个组件，
//! 函数名用大驼峰（PascalCase），返回值是 `Element`（界面元素）。
//!
//! 组件之间通过 **props（属性）** 传数据，写法类似 HTML 属性：
//!
//! ```text
//! BookCard { book: some_book }
//! ```

pub mod article_card;
pub mod book_card;
pub mod comment_section;
pub mod empty_state;
pub mod footer;
pub mod navbar;
pub mod pagination;

pub use article_card::ArticleCard;
pub use book_card::BookCard;
pub use comment_section::CommentSection;
pub use empty_state::EmptyState;
pub use footer::Footer;
pub use navbar::Navbar;
#[cfg(feature = "mobile")]
pub(crate) use pagination::mobile_visible_count;
#[cfg(feature = "mobile")]
pub use pagination::MobileLoadMore;
#[cfg(not(feature = "mobile"))]
pub use pagination::Pagination;
