//! 顶部导航栏（改版）
//!
//! 布局参考用户提供的设计图：
//!
//! **移动端（<768px）：**
//!   1. 深色「工具条」：左侧登录/注册，右侧搜索框
//!   2. 居中 Logo
//!   3. 一条「MENU」条，带汉堡图标；点击展开抽屉式菜单
//!
//! **大屏（≥768px）：**
//!   横向布局：Logo · 导航链接 · 搜索框 · 用户操作，全部一行展示。
//!
//! 知识点：
//! - `use_signal` 管理「菜单是否展开」「搜索框文字」两个状态；
//! - `form` + `onsubmit` 处理搜索提交；
//! - 用 `navigator.push` 跳转到搜索结果页。

use dioxus::prelude::*;

use crate::route::Route;
use crate::state::{use_current_user, use_is_logged_in, use_store};

/// 导航栏组件。
#[component]
pub fn Navbar() -> Element {
    let mut store = use_store();
    let navigator = use_navigator();
    let current_user = use_current_user();
    let logged_in = use_is_logged_in();

    // 移动端抽屉是否展开
    let mut menu_open = use_signal(|| false);
    // 搜索框输入值
    let mut search_text = use_signal(String::new);

    // 右侧用户操作区（复用移动端和桌面端）
    let user_actions = if let Some(user) = current_user {
        rsx! {
            Link { to: Route::Profile {}, class: "topbar-user", title: "个人中心", "{user.username}" }
            button {
                class: "topbar-link",
                onclick: move |_| {
                    store.write().logout();
                    navigator.push(Route::Home {});
                },
                "退出"
            }
        }
    } else {
        rsx! {
            Link { to: Route::Register {}, class: "topbar-link", "注册" }
            Link { to: Route::Login {}, class: "topbar-link topbar-link-primary", "登录" }
        }
    };

    // 提交搜索：把关键词 URL 编码后跳转到搜索页
    let on_search_submit = move |event: Event<FormData>| {
        event.prevent_default();
        let raw = search_text.read().clone();
        if raw.trim().is_empty() {
            return;
        }
        let encoded = encode_uri_component(&raw);
        navigator.push(Route::Search { query: encoded });
        menu_open.set(false);
    };

    // 导航链接列表（首页 / 文章 / 书籍 / 写文章）
    let nav_links = rsx! {
        Link {
            to: Route::Home {},
            class: "nav-link",
            active_class: "nav-link-active",
            "首页"
        }
        Link {
            to: Route::ArticleList {},
            class: "nav-link",
            active_class: "nav-link-active",
            "文章"
        }
        Link {
            to: Route::BookList {},
            class: "nav-link",
            active_class: "nav-link-active",
            "书籍"
        }
        if logged_in {
            Link {
                to: Route::ArticleNew {},
                class: "nav-link",
                active_class: "nav-link-active",
                "写文章"
            }
        }
    };

    rsx! {
        header { class: "site-header",
            // ========== 顶部深色工具条（登录 + 搜索） ==========
            div { class: "top-bar",
                div { class: "top-bar-inner container",
                    div { class: "top-bar-left", {user_actions} }
                    form { class: "search-form", onsubmit: on_search_submit,
                        input {
                            class: "search-input",
                            r#type: "search",
                            placeholder: "搜索书籍或文章…",
                            value: "{search_text}",
                            oninput: move |event| search_text.set(event.value()),
                        }
                        button { class: "search-btn", r#type: "submit", "🔍" }
                    }
                }
            }

            // ========== 大屏：Logo 在左，菜单在右（同一行） ==========
            // 品牌：IQBK 智慧积木，主推域名 iqbk.com
            div { class: "desktop-bar",
                div { class: "container desktop-bar-inner",
                    Link { to: Route::Home {}, class: "brand", BrandLockup {} }
                    nav { class: "desktop-menu", {nav_links} }
                }
            }

            // ========== 移动端：Logo 与 MENU 合并成一行 + 抽屉 ==========
            // 点击整行（Logo 或右侧图标）都能展开 / 收起菜单。
            div { class: "mobile-menu-bar",
                button {
                    class: "menu-toggle",
                    onclick: move |_| menu_open.set(!menu_open()),
                    // 用 Logo 代替原来的 “MENU” 文字
                    span { class: "brand brand-in-menu", BrandLockup {} }
                    // 汉堡图标 / 关闭图标
                    span { class: "menu-icon",
                        if menu_open() { "✕" } else { "☰" }
                    }
                }
            }

            if menu_open() {
                nav { class: "mobile-drawer",
                    div { class: "container",
                        Link {
                            to: Route::Home {},
                            class: "drawer-link",
                            onclick: move |_| menu_open.set(false),
                            "首页"
                        }
                        Link {
                            to: Route::ArticleList {},
                            class: "drawer-link",
                            onclick: move |_| menu_open.set(false),
                            "文章"
                        }
                        Link {
                            to: Route::BookList {},
                            class: "drawer-link",
                            onclick: move |_| menu_open.set(false),
                            "书籍"
                        }
                        if logged_in {
                            Link {
                                to: Route::ArticleNew {},
                                class: "drawer-link",
                                onclick: move |_| menu_open.set(false),
                                "写文章"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Logo 组合：IQBK 四个字母做成彩色积木块 + “智慧积木” + 域名。
///
/// 抽成组件，桌面端和移动端共用同一份结构，保证两处样式完全一致。
#[component]
fn BrandLockup() -> Element {
    rsx! {
        // 四个字母 = 四块彩色积木，颜色和倾斜角度都不同
        span { class: "brand-bricks",
            span { class: "brick brick-1", "I" }
            span { class: "brick brick-2", "Q" }
            span { class: "brick brick-3", "B" }
            span { class: "brick brick-4", "K" }
        }
        span { class: "brand-copy",
            span { class: "brand-text", "智慧积木" }
            span { class: "brand-domain", "iqbk.com" }
        }
    }
}

/// URL 编码：把中文和特殊字符变成 `%xx`，保证可以放进路由路径。
///
/// 与 [`crate::pages::search::decode_uri_component`] 配套使用。
fn encode_uri_component(input: &str) -> String {
    let mut out = String::new();
    for byte in input.as_bytes() {
        match byte {
            b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    out
}
