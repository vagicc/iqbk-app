//! 评论中心页：`/comments`
//!
//! 汇总全站所有评论（书籍 + 文章），最新在前。
//! 每条评论都能点回它所属的书籍或文章。

use dioxus::prelude::*;

use crate::components::EmptyState;
use crate::models::CommentTarget;
use crate::route::Route;
use crate::state::use_store;

/// 评论中心页。
#[component]
pub fn Comments() -> Element {
    let store = use_store();

    // 全站评论（已按时间倒序）
    let comments = store.read().all_comments();

    rsx! {
        document::Title { "评论中心 · IQBK" }

        section { class: "container section",
            div { class: "section-head",
                h2 { "评论中心" }
                p { class: "muted", "共 {comments.len()} 条评论，点击可回到原页面" }
            }

            if comments.is_empty() {
                EmptyState { title: "还没有评论", hint: "去书籍或文章详情页写下第一条评论吧" }
            } else {
                div { class: "comment-list panel",
                    for comment in comments {
                        div { class: "comment", key: "{comment.id}",
                            div { class: "avatar", "{comment.avatar_text()}" }
                            div { class: "comment-main",
                                div { class: "comment-head",
                                    strong { "{comment.author}" }
                                    span { class: "muted", "{comment.create_text()}" }
                                }
                                p { class: "comment-content", "{comment.content}" }

                                // 评论来源：根据 target 类型跳转到不同页面。
                                // match 的两种写法都在这里体现。
                                match &comment.target {
                                    CommentTarget::Book(id) => rsx! {
                                        Link {
                                            to: Route::BookDetail { id: *id },
                                            class: "comment-source",
                                            "评论了书籍《{store.read().comment_target_title(&comment.target)}》"
                                        }
                                    },
                                    CommentTarget::Article(id) => rsx! {
                                        Link {
                                            to: Route::ArticleDetail { id: *id },
                                            class: "comment-source",
                                            "评论了文章《{store.read().comment_target_title(&comment.target)}》"
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
