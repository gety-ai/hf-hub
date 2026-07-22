//! Route every request — Hub API, file transfers, and Xet CAS traffic — through a proxy,
//! and bound how long connecting and stalled reads may take.
//!
//! `proxy_url` covers all three HTTP paths hf-hub uses: the main client, the internal
//! no-redirect client that resolves file metadata, and the client `hf-xet` builds for Xet
//! transfers. Without it, only the first two follow the `HTTP_PROXY` / `HTTPS_PROXY` /
//! `ALL_PROXY` environment variables, and setting `proxy_url` bypasses those entirely.
//!
//! Run against a local proxy (this one is a no-op unless something listens on the port):
//!   HF_PROXY_URL=http://127.0.0.1:10808 cargo run -p examples --example proxy
//!
//! SOCKS proxies (`socks5://`, `socks5h://`) need the `socks` feature on hf-hub.

use std::time::Duration;

use hf_hub::HFClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Ok(proxy_url) = std::env::var("HF_PROXY_URL") else {
        eprintln!("set HF_PROXY_URL to run this example, e.g. HF_PROXY_URL=http://127.0.0.1:10808");
        return Ok(());
    };

    let client = HFClient::builder()
        .proxy_url(&proxy_url)
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .build()?;

    println!("routing {} through {proxy_url}", client.endpoint());

    let repo = client.model("openai-community", "gpt2");
    let info = repo.info().send().await?;
    println!("model {} last modified {}", info.id, info.last_modified.as_deref().unwrap_or("unknown"));

    // Goes through the Xet path for Xet-backed files, which the same proxy now covers.
    let bytes = repo.download_file_to_bytes().filename("config.json").send().await?;
    println!("config.json: {} bytes", bytes.len());

    Ok(())
}
