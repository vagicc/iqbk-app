//! 前端数据状态与 API 响应模型。
//!
//! 内容由 Axum 服务从 PostgreSQL 读取；本模块只缓存当前界面需要的数据，
//! 不再提供本地演示账号或内容写入逻辑。

use serde::{Deserialize, Serialize};

use crate::models::{Article, Book, BookChapter, Comment, CommentTarget};

/// 当前登录用户的前端表示。
///
/// 登录接口接入后由认证 API 填充；当前阶段始终为 `None`。
#[derive(Clone, PartialEq, Debug)]
pub struct User {
    pub id: i32,
    pub username: String,
}

/// 搜索结果中的一条书籍或文章记录。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub kind: String,
    pub id: i32,
    pub title: String,
    pub summary: String,
    pub category: Option<String>,
    pub author: Option<String>,
    pub matched_text: String,
}

/// 后端全站搜索的结果汇总。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchOutcome {
    pub items: Vec<SearchResult>,
    pub book_count: usize,
    pub article_count: usize,
}

/// Dioxus 组件共享的只读内容缓存。
pub struct AppState {
    pub books: Vec<Book>,
    pub chapters: Vec<BookChapter>,
    pub articles: Vec<Article>,
    pub comments: Vec<Comment>,
    pub book_categories: Vec<String>,
    pub article_categories: Vec<String>,
    /// 认证 API 尚未接入，因此启动时保持未登录。
    pub current_user: Option<User>,
}

impl AppState {
    /// 创建空缓存，等待后端 API 返回数据。
    pub fn empty() -> Self {
        Self {
            books: Vec::new(),
            chapters: Vec::new(),
            articles: Vec::new(),
            comments: Vec::new(),
            book_categories: Vec::new(),
            article_categories: Vec::new(),
            current_user: None,
        }
    }

    /// 用后端返回的只读数据初始化前端状态。
    pub fn replace_content(
        &mut self,
        books: Vec<Book>,
        chapters: Vec<BookChapter>,
        articles: Vec<Article>,
        comments: Vec<Comment>,
        book_categories: Vec<String>,
        article_categories: Vec<String>,
    ) {
        self.books = books;
        self.chapters = chapters;
        self.articles = articles;
        self.comments = comments;
        self.book_categories = book_categories;
        self.article_categories = article_categories;
    }

    /// 当前是否已登录。
    pub fn is_logged_in(&self) -> bool {
        self.current_user.is_some()
    }

    /// 清除前端的登录状态。
    pub fn logout(&mut self) {
        self.current_user = None;
    }

    /// 根据 ID 找书。
    pub fn find_book(&self, id: i32) -> Option<Book> {
        self.books.iter().find(|book| book.id == id).cloned()
    }

    /// 根据 ID 找文章。
    pub fn find_article(&self, id: i32) -> Option<Article> {
        self.articles
            .iter()
            .find(|article| article.id == id)
            .cloned()
    }

    /// 根据 ID 找已发布章节。
    pub fn find_chapter(&self, id: i32) -> Option<BookChapter> {
        self.chapters
            .iter()
            .find(|chapter| chapter.id == id && chapter.publish)
            .cloned()
    }

    /// 返回某本书的章节目录。
    pub fn chapters_of(&self, book_id: i32) -> Vec<BookChapter> {
        let mut chapters: Vec<BookChapter> = self
            .chapters
            .iter()
            .filter(|chapter| chapter.book_id == book_id && chapter.publish)
            .cloned()
            .collect();
        chapters.sort_by_key(|chapter| chapter.id);
        chapters
    }

    /// 返回某个书籍或文章的评论，最新评论排在前面。
    pub fn comments_for(&self, target: &CommentTarget) -> Vec<Comment> {
        let mut comments: Vec<Comment> = self
            .comments
            .iter()
            .filter(|comment| &comment.target == target)
            .cloned()
            .collect();
        comments.sort_by_key(|comment| std::cmp::Reverse(comment.create_time));
        comments
    }

    /// 首页统计数据：(书籍数, 文章数, 评论数)。
    pub fn stats(&self) -> (usize, usize, usize) {
        (self.books.len(), self.articles.len(), self.comments.len())
    }

    /// 全站评论，按时间倒序。
    pub fn all_comments(&self) -> Vec<Comment> {
        let mut comments = self.comments.clone();
        comments.sort_by_key(|comment| std::cmp::Reverse(comment.create_time));
        comments
    }

    /// 评论目标的标题，用于评论中心显示来源。
    pub fn comment_target_title(&self, target: &CommentTarget) -> String {
        match target {
            CommentTarget::Book(id) => self
                .find_book(*id)
                .map(|book| book.name)
                .unwrap_or_else(|| "未知书籍".to_string()),
            CommentTarget::Article(id) => self
                .find_article(*id)
                .map(|article| article.title)
                .unwrap_or_else(|| "未知文章".to_string()),
        }
    }
}
