use std::sync::OnceLock;
use std::time::Duration;

use reqwest::{Client, RequestBuilder, Response};
use serde::Serialize;
use tokio::runtime::{Builder, Runtime};

static ENV_LOADED: OnceLock<()> = OnceLock::new();
static CLIENT: OnceLock<Client> = OnceLock::new();
static RUNTIME: OnceLock<Runtime> = OnceLock::new();

fn base_url() -> Result<String, String> {
    ENV_LOADED.get_or_init(|| {
        let _ = dotenvy::dotenv();
    });

    std::env::var("API_BASE_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            "未配置 API_BASE_URL 环境变量（请在 .env 或系统环境变量中设置）".to_string()
        })
}

fn build_url(path: &str) -> Result<String, String> {
    if path.starts_with("http://") || path.starts_with("https://") {
        return Ok(path.to_string());
    }

    let base_url = base_url()?;
    Ok(format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    ))
}

fn client() -> Result<&'static Client, String> {
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }

    let built = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|err| format!("创建 HTTP 客户端失败: {err}"))?;

    let _ = CLIENT.set(built);
    Ok(CLIENT.get().expect("HTTP client initialized"))
}

fn runtime() -> Result<&'static Runtime, String> {
    if let Some(runtime) = RUNTIME.get() {
        return Ok(runtime);
    }

    let built = Builder::new_multi_thread()
        .enable_all()
        .thread_name("http-client")
        .build()
        .map_err(|err| format!("创建 HTTP 运行时失败: {err}"))?;

    let _ = RUNTIME.set(built);
    Ok(RUNTIME.get().expect("HTTP runtime initialized"))
}

async fn into_text(response: Response) -> Result<String, String> {
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|err| format!("读取响应失败: {err}"))?;

    if status.is_success() {
        Ok(text)
    } else {
        Err(format!("HTTP {status}: {text}"))
    }
}

async fn send(request: RequestBuilder) -> Result<String, String> {
    let runtime = runtime()?;

    runtime
        .spawn(async move {
            let response = request
                .send()
                .await
                .map_err(|err| format!("请求失败: {err}"))?;
            into_text(response).await
        })
        .await
        .map_err(|err| format!("HTTP 任务失败: {err}"))?
}

/// 异步发送 GET 请求，`path` 可以是相对路径（如 `/api/users`）或完整 URL。
#[allow(dead_code)]
pub(crate) async fn get(path: &str) -> Result<String, String> {
    let request = client()?.get(build_url(path)?);
    send(request).await
}

/// 异步发送 JSON POST 请求，`path` 可以是相对路径（如 `/api/login`）或完整 URL。
#[allow(dead_code)]
pub(crate) async fn post_json<T: Serialize + ?Sized>(
    path: &str,
    body: &T,
) -> Result<String, String> {
    let request = client()?.post(build_url(path)?).json(body);
    send(request).await
}
