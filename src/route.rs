//! # 路由（route）
//!
//! 前端路由负责“URL 和页面之间的对应关系”。
//! 例如浏览器访问 `/books/3`，就应该显示 3 号书的详情页。
//!
//! Dioxus 的路由写法：
//! 1. 定义一个枚举 `Route`，每个变体对应一个页面；
//! 2. 用 `#[derive(Routable)]` 自动生成解析代码；
//! 3. 用 `#[route("/路径")]` 指定 URL；
//! 4. 在根组件里渲染 `Router::<Route> {}`。
//!
//!
//! ## 路由优先级
//!
//! `dioxus-router` 会按“静态路径 > 动态路径 > 通配符”的顺序匹配，
//! 所以 `/articles/new` 不会误匹配到 `/articles/:id`。

use dioxus::prelude::*;

use crate::components::{Footer, Navbar};
use crate::pages::{
    ArticleDetail, ArticleList, ArticleNew, BookDetail, BookList, ChapterDetail, Comments, Contact,
    Home, Login, NotFound, Profile, Register, Search,
};

/// 全站路由表。
///
/// `#[derive(Routable, ...)]` 需要同时派生 `Clone`、`PartialEq`、`Debug`。
#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    // `#[layout(Shell)]` 表示下面这些页面都套用 `Shell` 布局
    // （即“导航栏 + 内容 + 页脚”）。
    #[layout(Shell)]
    /// 首页
    #[route("/")]
    Home {},

    /// 书籍列表（全部书籍，每页 18 本）
    #[route("/books")]
    BookList {},

    /// 书籍详情：`:id` 是动态参数，会传给 `BookDetail` 的 `id` 参数
    #[route("/books/:id")]
    BookDetail { id: i32 },

    /// 章节阅读页：两个动态参数的名字必须和组件参数一一对应
    #[route("/books/:book_id/chapters/:chapter_id")]
    ChapterDetail { book_id: i32, chapter_id: i32 },

    /// 文章列表（全部文章，每页 38 篇）
    #[route("/articles")]
    ArticleList {},

    /// 发表文章（需要登录）
    #[route("/articles/new")]
    ArticleNew {},

    /// 文章详情
    #[route("/articles/:id")]
    ArticleDetail { id: i32 },

    /// 登录
    #[route("/login")]
    Login {},

    /// 注册
    #[route("/register")]
    Register {},

    /// 评论中心
    #[route("/comments")]
    Comments {},

    /// 搜索结果：`:query` 是关键词（URL 编码后的）
    #[route("/search/:query")]
    Search { query: String },

    /// 联系本站
    #[route("/contact")]
    Contact {},

    /// 个人中心（需要登录）
    #[route("/profile")]
    Profile {},

    /// 404：`:..segments` 是通配符，匹配所有未命中的路径
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

/// 全站布局组件。
///
/// 布局组件里必须放一个 [`Outlet`]，它表示“当前路由对应的页面渲染在这里”。
#[component]
fn Shell() -> Element {
    rsx! {
        Navbar {}
        main { class: "site-main",
            Outlet::<Route> {}
        }
        Footer {}
    }
}
