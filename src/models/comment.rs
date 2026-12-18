//! 评论 API 的 JSON 数据结构。
//!
//! 评论表由 `iqbk-frontend` 后端迁移创建。本类型与后端的响应 DTO 一起构成 API 契约。

use serde::{Deserialize, Serialize};

use crate::models::{format_timestamp, initial};

/// 评论挂载的目标：一本书或一篇文章。
///
/// serde 默认会把 `CommentTarget::Book(3)` 编码为 `{"Book":3}`。
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum CommentTarget {
    /// 书籍 ID
    Book(i32),
    /// 文章 ID
    Article(i32),
}

/// 一条由后端读取的评论。
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Comment {
    pub id: i32,
    pub target: CommentTarget,
    pub author: String,
    pub content: String,
    /// Unix 时间戳，单位为秒。
    pub create_time: i64,
}

impl Comment {
    /// 评论时间的可读格式。
    pub fn create_text(&self) -> String {
        format_timestamp(self.create_time)
    }

    /// 评论人头像上的首字。
    pub fn avatar_text(&self) -> String {
        initial(&self.author)
    }
}
