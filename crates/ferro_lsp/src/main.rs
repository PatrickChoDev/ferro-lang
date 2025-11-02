use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    ferro_lsp::run_stdio().await
}
