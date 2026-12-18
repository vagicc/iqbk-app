//! 前端 API 客户端。
//!
//! 页面不直接拼 HTTP 请求；统一由本模块和 Axum 后端通信。
//! 后端地址通过 `IQBK_API_BASE_URL` 编译期环境变量配置，默认使用本机开发地址。
//!

use serde::Deserialize;

use crate::data::SearchOutcome;
use crate::models::{Article, Book, BookChapter, Comment};

const CLIENT_PLATFORM_HEADER: &str = "x-client-platform";

/// 未配置 `IQBK_API_BASE_URL` 时使用的本机开发地址。
const DEFAULT_API_BASE_URL: &str = "http://127.0.0.1:3000";

fn client_platform() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    {
        "web"
    }

    #[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
    {
        "mobile"
    }

    #[cfg(all(not(target_arch = "wasm32"), target_os = "ios"))]
    {
        "mobile"
    }

    #[cfg(all(
        not(target_arch = "wasm32"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    {
        "desktop"
    }
}

fn with_client_platform(builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    builder.header(CLIENT_PLATFORM_HEADER, client_platform())
}

fn endpoint(path: &str) -> String {
    let base_url = option_env!("IQBK_API_BASE_URL").unwrap_or(DEFAULT_API_BASE_URL);
    format!("{}/api/{path}", base_url.trim_end_matches('/'))
}

/// 应用启动时读取的列表数据。
///
/// 正文较长的文章和章节由详情接口按需读取，避免启动时下载全部正文。
#[derive(Clone, Debug, Deserialize)]
pub struct ApiBootstrap {
    pub books: Vec<Book>,
    pub chapters: Vec<BookChapter>,
    pub articles: Vec<Article>,
    pub comments: Vec<Comment>,
    pub book_categories: Vec<String>,
    pub article_categories: Vec<String>,
}

/// 从 Axum 后端读取应用首页及列表页所需数据。
pub async fn bootstrap() -> Result<ApiBootstrap, String> {
    get_json(&endpoint("bootstrap")).await
}

/// 读取文章正文。
pub async fn article(id: i32) -> Result<Article, String> {
    get_json(&endpoint(&format!("articles/{id}"))).await
}

/// 读取章节正文。
pub async fn chapter(id: i32) -> Result<BookChapter, String> {
    get_json(&endpoint(&format!("chapters/{id}"))).await
}

/// 在后端搜索书籍和文章。
pub async fn search(query: &str) -> Result<SearchOutcome, String> {
    let url = endpoint("search");
    let response = with_client_platform(reqwest::Client::new().get(url))
        .query(&[("q", query)])
        .send()
        .await
        .map_err(|error| format!("无法连接 API 服务：{error}"))?;

    decode_response(response).await
}

async fn get_json<T: for<'de> Deserialize<'de>>(url: &str) -> Result<T, String> {
    let response = with_client_platform(reqwest::Client::new().get(url))
        .send()
        .await
        .map_err(|error| format!("无法连接 API 服务：{error}"))?;
    decode_response(response).await
}

async fn decode_response<T: for<'de> Deserialize<'de>>(
    response: reqwest::Response,
) -> Result<T, String> {
    let status = response.status();
    let request_id = response
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .unwrap_or_else(|| "不可用".to_string());
    if !status.is_success() {
        let body = response.text().await.map_err(|error| {
            format!("API 返回 HTTP {status}（请求编号 {request_id}），且错误详情读取失败：{error}")
        })?;
        return Err(format!(
            "API 返回 HTTP {status}（请求编号 {request_id}）：{body}"
        ));
    }

    response
        .json()
        .await
        .map_err(|error| format!("API 响应 JSON 格式无效（请求编号 {request_id}）：{error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_include_the_compiled_client_platform() {
        let request = with_client_platform(reqwest::Client::new().get("http://localhost"))
            .build()
            .expect("client platform header should be valid");

        assert_eq!(
            request
                .headers()
                .get(CLIENT_PLATFORM_HEADER)
                .and_then(|value| value.to_str().ok()),
            Some(client_platform())
        );
    }

    #[test]
    fn api_endpoint_uses_the_build_time_base_url() {
        let base_url = option_env!("IQBK_API_BASE_URL").unwrap_or(DEFAULT_API_BASE_URL);
        assert_eq!(
            endpoint("health"),
            format!("{}/api/health", base_url.trim_end_matches('/'))
        );
    }
}
