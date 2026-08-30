use anyhow::Result;
use waihanga::{api, auth};

#[tokio::main]
async fn main() -> Result<()> {
    let key = auth::api_key("anthropic")?;
    println!("[ok] loaded ANTHROPIC_API_KEY ({} chars)", key.len());

    println!("[..] pinging Anthropic");
    let reply = api::anthropic::send(&key, "Reply with exactly: pong").await?;
    println!("[ok] Claude replied: {}", reply);

    Ok(())
}
