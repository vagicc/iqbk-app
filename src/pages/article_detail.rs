//! 文章详情页：`/articles/:id`

use dioxus::prelude::*;

use crate::components::{CommentSection, EmptyState};
use crate::models::{Article, CommentTarget};
use crate::route::Route;
use crate::state::use_store;

/// 文章详情页。
#[component]
pub fn ArticleDetail(id: i32) -> Element {
    let store = use_store();

    // 正文按需请求，列表初始化时不下载全部文章内容。
    let article_resource = use_resource(use_reactive!(|(id,)| async move {
        crate::api::article(id).await
    }));
    let article_result = article_resource.read().clone();
    let article = match article_result {
        None => {
            return rsx! {
                document::Title { "文章加载中 · IQBK" }
                section { class: "container section",
                    p { class: "muted", "正在加载文章正文……" }
                }
            };
        }
        Some(Err(error)) => {
            return rsx! {
                document::Title { "文章加载失败 · IQBK" }
                section { class: "container section",
                    EmptyState { title: "无法加载这篇文章", hint: "{error}" }
                    div { class: "center",
                        Link { to: Route::Home {}, class: "btn btn-ghost", "返回首页" }
                    }
                }
            };
        }
        Some(Ok(article)) => article,
    };

    // 侧边栏推荐：其他文章，最多 4 篇
    let more: Vec<Article> = store
        .read()
        .articles
        .iter()
        .filter(|item| item.id != article.id)
        .take(4)
        .cloned()
        .collect();

    rsx! {
        document::Title { "{article.title} · IQBK" }

        section { class: "container section",
            nav { class: "breadcrumb",
                Link { to: Route::Home {}, "首页" }
                span { class: "sep", "/" }
                span { "{article.title}" }
            }

            div { class: "detail-layout",
                div { class: "detail-main",
                    article { class: "article-detail",
                        div { class: "tag-row",
                            span { class: "tag", "{article.category_text()}" }
                        }
                        h1 { class: "article-title", "{article.title}" }

                        div { class: "article-meta",
                            span { "作者：{article.author_text()}" }
                            span { class: "sep", "·" }
                            span { "{article.create_text()}" }
                            span { class: "sep", "·" }
                            span { "{article.visit} 次阅读" }
                        }

                        // 正文按空行切开，每段渲染成一个 <p>。
                        div { class: "article-body",
                            for (index, paragraph) in article.content.split("\n\n").enumerate() {
                                p { key: "{index}", "{paragraph}" }
                            }
                        }
                    }

                    // 评论区
                    CommentSection { target: CommentTarget::Article(article.id) }
                }

                aside { class: "detail-aside",
                    div { class: "panel",
                        h3 { class: "panel-title", "文章信息" }
                        dl { class: "fact-list",
                            dt { "分类" }
                            dd { "{article.category_text()}" }
                            dt { "作者" }
                            dd { "{article.author_text()}" }
                            dt { "阅读" }
                            dd { "{article.visit} 次" }
                            dt { "收藏" }
                            dd { "{article.collect} 次" }
                            dt { "分享" }
                            dd { "{article.share} 次" }
                        }
                    }

                    div { class: "panel",
                        h3 { class: "panel-title", "继续阅读" }
                        ul { class: "mini-list",
                            for item in more {
                                li { key: "{item.id}",
                                    Link { to: Route::ArticleDetail { id: item.id }, class: "mini-title", "{item.title}" }
                                    span { class: "muted", "{item.author_text()}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
