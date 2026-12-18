//! 分页组件：书籍列表、文章列表共用。

use dioxus::prelude::*;

#[cfg(feature = "mobile")]
pub(crate) fn mobile_visible_count(page: usize, total: usize, batch_size: usize) -> usize {
    page.saturating_mul(batch_size).min(total)
}

/// 桌面端和 Web 端的页码导航条。
#[component]
pub fn Pagination(mut page: Signal<usize>, total: usize) -> Element {
    if total <= 1 {
        return rsx! {};
    }

    let current = page();

    rsx! {
        nav { class: "pagination",
            button {
                class: "page-btn",
                disabled: current <= 1,
                onclick: move |_| {
                    if current > 1 {
                        page.set(current - 1);
                    }
                },
                "上一页"
            }

            for number in 1..=total {
                button {
                    class: if number == current { "page-btn page-current" } else { "page-btn" },
                    onclick: move |_| page.set(number),
                    "{number}"
                }
            }

            button {
                class: "page-btn",
                disabled: current >= total,
                onclick: move |_| {
                    if current < total {
                        page.set(current + 1);
                    }
                },
                "下一页"
            }
        }
    }
}

/// 移动端列表的滚动触底触发器：进入可视区域时追加下一批缓存数据。
#[cfg(feature = "mobile")]
#[component]
pub fn MobileLoadMore(mut page: Signal<usize>, total: usize) -> Element {
    if page() >= total {
        return rsx! {
            p { class: "load-more-status muted", "已经到底了" }
        };
    }

    rsx! {
        div {
            class: "load-more-trigger muted",
            role: "status",
            onvisible: move |event| {
                if let Ok(true) = event.data().is_intersecting() {
                    page.set((page() + 1).min(total));
                }
            },
            "继续向下滚动，加载更多"
        }
    }
}

#[cfg(all(test, feature = "mobile"))]
mod tests {
    use super::mobile_visible_count;

    #[test]
    fn mobile_batches_append_without_hiding_previous_items() {
        assert_eq!(mobile_visible_count(1, 41, 18), 18);
        assert_eq!(mobile_visible_count(2, 41, 18), 36);
        assert_eq!(mobile_visible_count(3, 41, 18), 41);
    }
}
