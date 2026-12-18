//! # IQBK 智慧积木（iqbk.com）（Dioxus 0.7）
//!
//! 一个用于学习 Dioxus 的完整示例项目，支持三种平台：
//!
//! * **Web**：`dx serve --platform web`
//! * **桌面**（Windows / Linux）：`dx serve --platform desktop`
//! * **移动端**（Android）：`dx serve --platform android`
//!
//! 建议阅读顺序：
//! 1. `main.rs`（本文件）：程序入口；
//! 2. `app.rs`：根组件、全局状态、样式；
//! 3. `route.rs`：路由表；
//! 4. `pages/`：各个页面；
//! 5. `components/`：可复用组件；
//! 6. `api.rs` + `models/` + `data/`：HTTP 客户端、数据模型与响应缓存。
//!
//! 更详细的说明见 `docs/01-项目树说明.md` 和 `docs/02-如何新增一个页面.md`。

// `mod` 用来声明模块。Rust 会把 `src/app.rs` 当作 `app` 模块的内容。
mod api;
mod app;
mod components;
mod data;
mod models;
mod pages;
mod route;
mod state;

/// 程序入口。
///
/// `dioxus::launch` 会根据 Cargo 特性自动选择平台：
/// * 开启 `web` 特性 -> 在浏览器里运行；
/// * 开启 `desktop` 特性 -> 打开一个桌面窗口；
/// * 开启 `mobile` 特性 -> 在安卓 / iOS WebView 里运行。
///
/// 所以三个平台共用同一个 `main` 函数，不需要写三份入口。
fn main() {
    #[cfg(feature = "desktop")]
    {
        // bundle.icon 用于安装包图标；这里设置运行时窗口图标。
        // Windows 任务栏使用单独的 taskbar_icon，见下方 Windows 分支。
        let icon = dioxus::desktop::icon_from_memory::<dioxus::desktop::tao::window::Icon>(
            include_bytes!("../assets/app-icon.png"),
        )
        .expect("无法读取桌面应用图标 assets/app-icon.png");

        let config = dioxus::desktop::Config::new().with_icon(icon);

        #[cfg(target_os = "linux")]
        {
            use dioxus::desktop::tao::{
                event_loop::EventLoopBuilder, platform::unix::EventLoopBuilderExtUnix,
            };

            let window =
                dioxus::desktop::WindowBuilder::new().with_title("IQBK 智慧积木 · iqbk.com");
            let mut event_loop = EventLoopBuilder::with_user_event();
            event_loop.with_app_id("com.iqbk.app");

            dioxus::LaunchBuilder::desktop()
                .with_cfg(
                    config
                        .with_event_loop(event_loop.build())
                        .with_window(window),
                )
                .launch(app::App);
        }

        #[cfg(target_os = "windows")]
        {
            use dioxus::desktop::tao::platform::windows::WindowBuilderExtWindows;

            let taskbar_icon = dioxus::desktop::icon_from_memory::<
                dioxus::desktop::tao::window::Icon,
            >(include_bytes!("../assets/app-icon.png"))
            .expect("无法读取任务栏图标 assets/app-icon.png");
            let window = dioxus::desktop::WindowBuilder::new()
                .with_title("IQBK 智慧积木 · iqbk.com")
                .with_taskbar_icon(Some(taskbar_icon));

            dioxus::LaunchBuilder::desktop()
                .with_cfg(config.with_window(window))
                .launch(app::App);
        }

        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        dioxus::LaunchBuilder::desktop()
            .with_cfg(config)
            .launch(app::App);
    }

    #[cfg(not(feature = "desktop"))]
    dioxus::launch(app::App);
}
