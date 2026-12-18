//! 评论区组件：书籍详情页和文章详情页共用。
//!
//! 这个组件把“评论相关”的所有逻辑收在一起：
//! * 显示评论列表；
//! * 已登录用户显示输入框，未登录用户显示登录提示；
//! * 提交时校验内容是否为空。
//!
//! 复用同一个组件，避免在书籍页和文章页各写一遍。

use dioxus::prelude::*;

use crate::components::EmptyState;
use crate::models::CommentTarget;
use crate::route::Route;
use crate::state::use_store;

/// 评论区。
///
/// # props
///
/// * `target`：评论挂在哪本书 / 哪篇文章上。
#[component]
pub fn CommentSection(target: CommentTarget) -> Element {
    let store = use_store();

    // 读取登录状态和评论列表。
    // 注意：这里先 clone 出数据，避免长期持有“读锁”。
    let is_logged_in = store.read().is_logged_in();
    let comments = store.read().comments_for(&target);
    let comment_count = comments.len();

    rsx! {
        section { class: "comments",
            div { class: "section-head",
                h2 { "评论" }
                span { class: "count-pill", "{comment_count}" }
            }

            // 登录与评论写入接口尚未开放，本阶段评论区只读。
            if !is_logged_in {
                div { class: "login-hint",
                    p { "评论目前为只读；登录和发表评论功能尚未开放。" }
                    Link { to: Route::Login {}, class: "btn btn-primary btn-sm", "查看登录说明" }
                }
            }

            // ===== 评论列表 =====
            div { class: "comment-list",
                if comments.is_empty() {
                    EmptyState { title: "还没有评论", hint: "成为第一个留下想法的人" }
                } else {
                    for comment in comments {
                        // key 帮助 Dioxus 高效地复用 DOM 节点。
                        // 列表渲染时建议总是提供唯一的 key。
                        div { class: "comment", key: "{comment.id}",
                            div { class: "avatar", "{comment.avatar_text()}" }
                            div { class: "comment-main",
                                div { class: "comment-head",
                                    strong { "{comment.author}" }
                                    span { class: "muted", "{comment.create_text()}" }
                                }
                                p { class: "comment-content", "{comment.content}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
