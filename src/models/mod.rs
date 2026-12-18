//! # 数据模型层（models）
//!
//! 这一层只负责“数据的形状”，不包含任何界面代码。
//! 你可以把它理解成数据库表在 Rust 里的对应物：
//!
//! | 数据库表                  | Rust 结构体          |
//! |---------------------------|----------------------|
//! | books                     | [`Book`]             |
//! | book_chapters             | [`BookChapter`]      |
//! | article                   | [`Article`]          |
//! | article_content           | 合并进 [`Article`]   |
//! | （示例项目新增的评论表）  | [`Comment`]          |
//!
//! ## 给 Rust 新手的提示
//!
//! * `pub` 表示这个类型/字段可以被其他模块使用（默认是私有的）。
//! * `Option<T>` 表示“可能有值，也可能没有值”，对应数据库里允许为 NULL 的列。
//!   例如 `author: Option<String>` 对应 `author ... DEFAULT NULL`。
//! * `#[derive(...)]` 是自动实现 trait 的语法：
//!   - `Clone`：可以调用 `.clone()` 复制一份（Rust 默认是“移动”语义）；
//!   - `PartialEq`：可以用 `==` 比较两个值是否相等；
//!   - `Debug`：可以用 `{:?}` 打印出来调试；
//!   - `Serialize` / `Deserialize`：可以和 JSON 互相转换（接后端 API 时要用）。
//!
//! 内容由 Axum API 返回，并通过 serde 反序列化成这些结构体。

// 数据模型保留了数据库的完整字段，但演示界面只用到其中一部分。
// 为了避免编译器对“没被读取过的字段”狂发警告，这里统一放行 dead_code。
// 真实项目中请按需删除这个属性，让编译器帮你发现无用的代码。
#![allow(dead_code)]

// 声明子模块。Rust 里每个文件都是一个模块，需要在父模块中“登记”。
pub mod article;
pub mod book;
pub mod comment;

// 把子模块里的类型“转发”出来，这样其他文件可以直接写
// `use crate::models::Book;`，而不用写 `crate::models::book::Book`。
pub use article::*;
pub use book::*;
pub use comment::*;

/// 把 Unix 时间戳（数据库里的 `create` 字段，单位：秒）格式化成人类可读的时间。
///
/// # 例子
/// ```text
/// format_timestamp(1_735_689_600) == "2025-01-01 08:00"
/// ```
///
/// 这里用 `chrono` 库把秒数转成 `UTC` 时间。
/// 注意：本项目在 Web 端的时区是 UTC，真实项目可以再按用户所在时区做转换。
pub fn format_timestamp(ts: i64) -> String {
    // DateTime::from_timestamp 返回 Option：时间戳非法时是 None
    match chrono::DateTime::from_timestamp(ts, 0) {
        Some(dt) => dt.format("%Y-%m-%d %H:%M").to_string(),
        None => "未知时间".to_string(),
    }
}

/// 取名字的第一个字符，用于生成“头像”。
///
/// 例如 `initial("临来笑笑生")` 返回 `"临"`。
/// 在界面上渲染成一个彩色的圆形头像，比显示一张真实图片更简单。
pub fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_else(|| "?".to_string())
}
