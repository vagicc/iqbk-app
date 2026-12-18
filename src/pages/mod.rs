//! # 页面模块（pages）
//!
//! 每个文件对应一个“页面”。页面本质上也是组件，只是它对应一个路由地址。
//! 例如 `home.rs` 里的 `Home` 对应 `/`，`book_detail.rs` 里的 `BookDetail` 对应 `/books/:id`。
//!
//! 新增页面时，通常需要做三件事（详见 `docs/02-如何新增一个页面.md`）：
//! 1. 在 `pages/` 下新建一个 `.rs` 文件并写页面组件；
//! 2. 在本文件里登记模块并 `pub use`；
//! 3. 在 `route.rs` 的 `Route` 枚举里加一条路由。

pub mod article_detail;
pub mod article_list;
pub mod article_new;
pub mod book_detail;
pub mod book_list;
pub mod chapter_detail;
mod chapter_text;
pub mod comments;
pub mod contact;
pub mod home;
pub mod login;
pub mod not_found;
pub mod profile;
pub mod register;
pub mod search;

pub use article_detail::ArticleDetail;
pub use article_list::ArticleList;
pub use article_new::ArticleNew;
pub use book_detail::BookDetail;
pub use book_list::BookList;
pub use chapter_detail::ChapterDetail;
pub use comments::Comments;
pub use contact::Contact;
pub use home::Home;
pub use login::Login;
pub use not_found::NotFound;
pub use profile::Profile;
pub use register::Register;
pub use search::Search;
