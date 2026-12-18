//! # 全局状态访问工具
//!
//! Dioxus 用 `Signal<T>` 保存“会变化的数据”。
//! 当 Signal 里的数据改变时，读过它的组件会自动重新渲染——这和 React 的 `useState` 很像。
//!
//! 本项目在根组件 `App` 里创建了一个 `Signal<AppState>`，
//! 并用 `use_context_provider` 把它放进“上下文”，
//! 任何子组件都可以用 [`use_store`] 取出来使用，不需要一层层传参数。

use dioxus::prelude::*;

use crate::data::{AppState, User};

/// 全应用共享的状态类型。
///
/// 起一个别名，是为了让函数签名更短、更好读：
/// `AppStore` 就等于 `Signal<AppState>`。
pub type AppStore = Signal<AppState>;

/// API 首次加载状态，供应用根组件控制加载、失败和正常页面。
#[derive(Clone, Debug, PartialEq)]
pub enum ApiStatus {
    Loading,
    Ready,
    Failed(String),
}

/// API 加载状态的共享 Signal 类型。
pub type ApiStatusStore = Signal<ApiStatus>;

/// 从上下文中取出全局状态。
///
/// # 为什么函数名以 `use_` 开头？
///
/// 在 Dioxus（以及 React）里，`use_xxx` 开头的函数叫 **Hook（钩子）**。
/// Hook 必须遵守两条规则：
/// 1. 只能在组件函数或其他 Hook 里调用；
/// 2. 每次渲染的调用顺序必须一致，不能放在 `if` / `for` 里。
pub fn use_store() -> AppStore {
    use_context::<AppStore>()
}

/// 读取当前登录用户。
///
/// 返回 `Option<User>`：
/// * `Some(user)` 表示已登录；
/// * `None` 表示未登录。
pub fn use_current_user() -> Option<User> {
    let store = use_store();
    // `.read()` 拿到只读借用，`.clone()` 复制一份再返回。
    // 先把结果放进变量，确保读锁在函数返回前就释放。
    let user = store.read().current_user.clone();
    user
}

/// 当前是否已登录。
pub fn use_is_logged_in() -> bool {
    let store = use_store();
    let logged_in = store.read().is_logged_in();
    logged_in
}
