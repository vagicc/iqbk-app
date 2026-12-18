//! 书籍相关的数据结构：对应数据库的 `books` 表和 `book_chapters` 表。

use serde::{Deserialize, Serialize};

/// 一本书，对应 `books` 表。
///
/// 字段名和数据库列名一一对应，方便你对照 SQL 学习。
/// 部分字段（如 seo_*）在当前界面中没有用到，但保留下来，
/// 是为了让你知道真实项目的数据模型长什么样。
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Book {
    /// 主键，对应 `id SERIAL PRIMARY KEY`
    pub id: i32,
    /// 书名，对应 `name`
    pub name: String,
    /// 作者，对应 `author`（允许为空）
    pub author: Option<String>,
    /// 出版社，对应 `publisher`
    pub publisher: Option<String>,
    /// 封面图地址，对应 `front_cover`。演示项目为空，界面会用渐变占位图代替。
    pub front_cover: Option<String>,
    /// 原书定价，对应 `price MONEY`。Rust 里用 f64 表示小数。
    pub price: f64,
    /// 分类 ID，对应 `category_id`
    pub category_id: Option<i32>,
    /// 分类名，对应 `category`
    pub category: Option<String>,
    /// 简介，对应 `description`
    pub description: Option<String>,
    /// 是否已完结，对应 `finish`
    pub finish: bool,
    /// 收藏次数，对应 `collect`
    pub collect: i64,
    /// SEO 标题，对应 `seo_title`
    pub seo_title: Option<String>,
    /// SEO 关键词，对应 `seo_keywords`
    pub seo_keywords: Option<String>,
    /// SEO 描述，对应 `seo_description`
    pub seo_description: Option<String>,
    /// 创建者 ID，对应 `create_id`
    pub create_id: Option<i32>,
    /// 创建时间（Unix 时间戳，秒），对应 `create_time`
    pub create_time: i64,
}

impl Book {
    /// 读取作者，如果没有填写就显示“佚名”。
    ///
    /// `Option` 的常用写法：
    /// * `self.author.clone().unwrap_or_else(|| "佚名".to_string())`
    /// * 或者像下面这样用 `as_deref()` 把 `Option<String>` 当成 `Option<&str>`
    pub fn author_text(&self) -> String {
        self.author.clone().unwrap_or_else(|| "佚名".to_string())
    }

    /// 读取分类，没有分类时显示“未分类”。
    pub fn category_text(&self) -> String {
        self.category
            .clone()
            .unwrap_or_else(|| "未分类".to_string())
    }

    /// 把价格格式化成 `¥23.00` 这样的字符串。
    pub fn price_text(&self) -> String {
        format!("¥{:.2}", self.price)
    }
}

/// 书籍章节，对应 `book_chapters` 表。
///
/// 章节正文在数据库里单独存放在 `book_chapters_content` 表，
/// 本项目为了让“章节阅读页”能直接演示，把正文也合并成了一个字段
/// `content`（真实项目建议拆成两个结构体，用 `chapter_id` 关联）。
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct BookChapter {
    /// 章节 ID
    pub id: i32,
    /// 所属书籍 ID，对应 `book_id`
    pub book_id: i32,
    /// 所属书籍名称，对应 `book_name`
    pub book_name: Option<String>,
    /// 作者，对应 `author`
    pub author: Option<String>,
    /// 章节标题，对应 `title`
    pub title: String,
    /// 章节正文，对应 `book_chapters_content.content`
    pub content: String,
    /// 阅读次数，对应 `visit`
    pub visit: i64,
    /// 上一章 ID，对应 `previous`
    pub previous: Option<i32>,
    /// 下一章 ID，对应 `next`
    pub next: Option<i32>,
    /// 是否已发布，对应 `publish`
    pub publish: bool,
    /// 创建者 ID，对应 `create_id`
    pub create_id: Option<i32>,
    /// 创建时间（Unix 时间戳），对应 `create`
    pub create: i64,
    /// 最后修改时间（Unix 时间戳），对应 `last_time`
    pub last_time: i64,
}
