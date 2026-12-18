//! 搜索结果页：`/search/:query`
//!
//! 顶部的搜索框提交后会跳转到这里，关键词作为路径参数传入。
//! 搜索范围：书名/作者/简介 + 文章标题/摘要/正文。

use dioxus::prelude::*;

use crate::components::EmptyState;
use crate::data::SearchResult;
use crate::route::Route;
/// 搜索结果页。
#[component]
pub fn Search(query: String) -> Element {
    // 对关键词做一次解码（路由参数是 URL 编码过的）
    let keyword = decode_uri_component(&query);

    let search_keyword = keyword.clone();
    let outcome_resource = use_resource(move || {
        let keyword = search_keyword.clone();
        async move { crate::api::search(&keyword).await }
    });
    let outcome_result = outcome_resource.read().clone();
    let outcome = match outcome_result {
        None => {
            return rsx! {
                document::Title { "搜索中 · IQBK" }
                section { class: "container section",
                    p { class: "muted", "正在搜索……" }
                }
            };
        }
        Some(Err(error)) => {
            return rsx! {
                document::Title { "搜索失败 · IQBK" }
                section { class: "container section",
                    EmptyState { title: "搜索服务暂不可用", hint: "{error}" }
                }
            };
        }
        Some(Ok(outcome)) => outcome,
    };

    rsx! {
        document::Title { "搜索「{keyword}」· IQBK" }

        section { class: "container section",
            nav { class: "breadcrumb",
                Link { to: Route::Home {}, "首页" }
                span { class: "sep", "/" }
                span { "搜索" }
            }

            div { class: "section-head",
                h2 { "搜索结果" }
                p { class: "muted",
                    "关键词：「{keyword}」，共找到 {outcome.items.len()} 条 \
                    （书籍 {outcome.book_count} / 文章 {outcome.article_count}）"
                }
            }

            if outcome.items.is_empty() {
                EmptyState {
                    title: "没有找到相关内容",
                    hint: "换个关键词试试，比如「三体」「Rust」「书评」",
                }
            } else {
                div { class: "search-list",
                    for item in outcome.items.iter() {
                        SearchResultCard { item: item.clone() }
                    }
                }
            }
        }
    }
}

/// 单条搜索结果卡片：书和文章共用一个组件，靠 `kind` 字段区分跳转目标。
#[component]
fn SearchResultCard(item: SearchResult) -> Element {
    let target_route = if item.kind == "book" {
        format!("/books/{}", item.id)
    } else {
        format!("/articles/{}", item.id)
    };

    let (kind_label, kind_class) = if item.kind == "book" {
        ("书籍", "tag")
    } else {
        ("文章", "tag tag-plain")
    };

    rsx! {
        a { href: "{target_route}", class: "search-card",
            div { class: "search-card-head",
                span { class: "{kind_class}", "{kind_label}" }
                if let Some(category) = &item.category {
                    span { class: "tag tag-plain", "{category}" }
                }
                if let Some(author) = &item.author {
                    span { class: "muted", "作者：{author}" }
                }
            }
            h3 { class: "search-card-title", "{item.title}" }
            p { class: "search-card-summary", "{item.summary}" }
        }
    }
}

/// 一个极简的 URL 解码函数。
///
/// Dioxus 的路由参数会自动编码（中文变成 `%xx`），这里手动解码回来。
/// 真实项目建议用 `urlencoding` crate，这里手写一份避免多一个依赖。
fn decode_uri_component(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut result = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                result.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            result.push(b' ');
        } else {
            result.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&result).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
