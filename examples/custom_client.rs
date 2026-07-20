//! Drive hf-hub with your own `reqwest` transport configuration.
//!
//! Demonstrates:
//! - Supplying a pre-built client for ordinary requests
//! - Supplying a builder for the no-redirect client behind the HEAD requests that resolve cached file metadata
//!
//! Both must be configured to cover every request path. hf-hub finishes the no-redirect
//! client itself so it can force `redirect::Policy::none()`.
//!
//! Requires no auth. Run: cargo run -p examples --example custom_client

use std::time::Duration;

use hf_hub::HFClient;

const APP_USER_AGENT: &str = "hf-hub-custom-client-example/1.0";

/// `reqwest::ClientBuilder` is consumed by `build()` and is not `Clone`, so the shared
/// transport settings are produced fresh for each of the two clients.
fn transport() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .pool_max_idle_per_host(16)
}

#[tokio::main]
async fn main() -> hf_hub::HFResult<()> {
    let cache_dir = tempfile::tempdir()?;

    let client = HFClient::builder()
        .cache_dir(cache_dir.path())
        .user_agent(APP_USER_AGENT)
        .client(transport().user_agent(APP_USER_AGENT).build()?)
        .no_redirect_client(transport())
        .build()?;

    let model = client.model("openai-community", "gpt2");

    // Repo info goes through the ordinary client.
    let info = model.info().send().await?;
    println!("Resolved {} at {}", info.id, info.sha.as_deref().unwrap_or("unknown"));

    // A cache-backed download resolves its metadata through the no-redirect client.
    let path = model.download_file().filename("config.json").send().await?;
    let size = std::fs::metadata(&path)?.len();
    println!("Downloaded {} ({size} bytes) over the custom transport", path.display());

    Ok(())
}
