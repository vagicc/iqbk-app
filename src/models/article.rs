//! 文章相关的数据结构：对应数据库的 `article` 表与 `article_content` 表。

use serde::{Deserialize, Serialize};

use crate::models::format_timestamp;

/// 一篇文章，对应 `article` 表。
///
/// 注意：数据库里正文单独存放在 `article_content` 表，
/// 本项目为了让演示代码更简单，把正文 `content` 也放进了这个结构体。
/// 真实项目中你可以拆成两个结构体，用 `article_id` 关联。
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Article {
    /// 文章 ID
    pub id: i32,
    /// 标题，对应 `title`
    pub title: String,
    /// 列表封面图，对应 `cover`
    pub cover: Option<String>,
    /// 文章摘要，对应 `summary`
    pub summary: Option<String>,
    /// SEO 标题
    pub seo_title: Option<String>,
    /// SEO 关键词
    pub seo_keywords: Option<String>,
    /// SEO 描述
    pub seo_description: Option<String>,
    /// 分类 ID
    pub category_id: Option<i32>,
    /// 分类名，对应 `category`
    pub category: Option<String>,
    /// 专栏 ID，0 表示不属于任何专栏
    pub columns_id: i32,
    /// 阅读权限：0 免费、1 登录、2 私密
    pub available: i16,
    /// 所属导航栏
    pub nav_id: Option<i32>,
    /// 阅读次数
    pub visit: i64,
    /// 收藏次数
    pub collect: i64,
    /// 分享次数
    pub share: i64,
    /// 发表用户 ID
    pub user_id: Option<i32>,
    /// 展示的发表人名字
    pub username: Option<String>,
    /// 创建时间（Unix 时间戳）
    pub create: i64,
    /// 最后修改时间（Unix 时间戳）
    pub last_time: i64,
    /// 正文，对应 `article_content.content`
    pub content: String,
}

impl Article {
    /// 发表人名字，没有时显示“匿名”。
    pub fn author_text(&self) -> String {
        self.username.clone().unwrap_or_else(|| "匿名".to_string())
    }

    /// 分类名，没有时显示“随笔”。
    pub fn category_text(&self) -> String {
        self.category.clone().unwrap_or_else(|| "随笔".to_string())
    }

    /// 摘要：如果作者没写摘要，就从正文截取前 80 个字符。
    ///
    /// `chars().take(80)` 按“字符”截取，而不是按字节，
    /// 这样中文不会被截成乱码（一个汉字在 UTF-8 里占 3 个字节）。
    pub fn summary_text(&self) -> String {
        if let Some(summary) = &self.summary {
            if !summary.trim().is_empty() {
                return summary.clone();
            }
        }
        let short: String = self.content.chars().take(80).collect();
        if self.content.chars().count() > 80 {
            format!("{short}…")
        } else {
            short
        }
    }

    /// 创建时间的可读格式，例如 `2025-06-01 10:00`。
    pub fn create_text(&self) -> String {
        format_timestamp(self.create)
    }

    /// 阅读权限的中文描述。
    pub fn available_text(&self) -> &'static str {
        match self.available {
            0 => "免费阅读",
            1 => "登录可见",
            _ => "私密",
        }
    }
}
