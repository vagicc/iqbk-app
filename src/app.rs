//! # 应用根组件
//!
//! `App` 是整个界面树的“根”。它做三件事：
//! 1. 创建全局状态并提供给所有子组件；
//! 2. 引入全局 CSS；
//! 3. 启动路由系统。

use dioxus::prelude::*;

use crate::data::AppState;
use crate::route::Route;
use crate::state::{ApiStatus, ApiStatusStore, AppStore};

/// 全局样式文件。
///
/// `asset!` 是 Dioxus 的资源宏：
/// * Web 端会把文件复制到静态资源目录并生成哈希文件名；
/// * 桌面端 / 移动端会把文件打包进可执行程序。
///
/// 这样同一行代码就能适配三个平台。
const MAIN_CSS: Asset = asset!("/assets/main.css");
const FAVICON: Asset = asset!("/assets/favicon.ico");

/// 应用根组件。
#[component]
pub fn App() -> Element {
    let mut show_back_to_top = use_signal(|| false);

    // 同时监听窗口、文档和触屏滚动，兼容移动浏览器使用不同滚动根节点的情况。
    use_future(move || async move {
        let mut scroll_events = document::eval(
            r#"
                let wasVisible = false;
                const reportScroll = () => {
                    const scrollTop = Math.max(
                        window.scrollY || 0,
                        document.documentElement?.scrollTop || 0,
                        document.body?.scrollTop || 0,
                        document.scrollingElement?.scrollTop || 0
                    );
                    const isVisible = scrollTop > 160;
                    if (isVisible !== wasVisible) {
                        wasVisible = isVisible;
                        dioxus.send(isVisible);
                    }
                };
                window.addEventListener("scroll", reportScroll, { passive: true });
                document.addEventListener("scroll", reportScroll, { passive: true, capture: true });
                document.addEventListener("touchmove", reportScroll, { passive: true });
                setInterval(reportScroll, 250);
                reportScroll();
                await new Promise(() => {});
            "#,
        );

        loop {
            match scroll_events.recv::<bool>().await {
                Ok(is_visible) => show_back_to_top.set(is_visible),
                Err(_) => {
                    show_back_to_top.set(false);
                    break;
                }
            }
        }
    });

    // 创建全局状态，并放进 Context。
    // 子组件通过 `use_context::<AppStore>()`（封装在 `use_store()` 里）取用。
    //
    // `Signal::new(...)` 创建一个可观察的变量：
    // 谁读过它，它变化时谁就会重新渲染。
    let store = use_context_provider(|| -> AppStore { Signal::new(AppState::empty()) });
    let api_status = use_context_provider(|| -> ApiStatusStore { Signal::new(ApiStatus::Loading) });

    // use_future 会在应用生命周期内运行一次异步任务。
    // 请求失败时记录明确错误，不使用本地 seed 数据伪装成 API 成功。
    let _bootstrap = use_future(move || {
        let mut store = store;
        let mut api_status = api_status;
        async move {
            match crate::api::bootstrap().await {
                Ok(data) => {
                    store.write().replace_content(
                        data.books,
                        data.chapters,
                        data.articles,
                        data.comments,
                        data.book_categories,
                        data.article_categories,
                    );
                    api_status.set(ApiStatus::Ready);
                }
                Err(error) => api_status.set(ApiStatus::Failed(error)),
            }
        }
    });

    let main_content = match api_status.read().clone() {
        ApiStatus::Loading => rsx! {
            main { class: "site-main",
                section { class: "container section",
                    h1 { "正在连接 IQBK API…" }
                    p { class: "muted", "正在从后端加载书籍、文章和评论。" }
                }
            }
        },
        ApiStatus::Failed(error) => rsx! {
            main { class: "site-main",
                section { class: "container section",
                    h1 { "无法加载应用数据" }
                    p { class: "form-error", "{error}" }
                    p { class: "muted",
                        "请确认 Axum API 已启动、数据库可连接且 IQBK_API_BASE_URL 配置正确，然后刷新页面。"
                    }
                }
            }
        },
        ApiStatus::Ready => rsx! {
            Router::<Route> {}
        },
    };

    rsx! {
        // 把 CSS 插入到 <head>，并设置移动端视口（让手机端按设备宽度渲染）
        document::Stylesheet { href: MAIN_CSS }
        document::Link { rel: "icon", href: FAVICON }
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, viewport-fit=cover"
        }
        document::Meta {
            name: "description",
            content: "IQBK 智慧积木（iqbk.com）：书籍、文章与评论的跨平台示例应用"
        }

        // API 数据加载完成后，Router 才渲染页面。
        {main_content}

        if show_back_to_top() {
            button {
                class: "back-to-top",
                type: "button",
                title: "返回顶部",
                aria_label: "返回页面顶部",
                onclick: move |_| {
                    let _ = document::eval("window.scrollTo({ top: 0, behavior: 'smooth' });");
                },
                svg {
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    path { d: "M12 19V5" }
                    path { d: "m5 12 7-7 7 7" }
                }
            }
        }
    }
}
