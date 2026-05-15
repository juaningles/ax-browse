use ax_browse::mcp::AxBrowseMcp;
use rmcp::ServiceExt;
use rmcp::transport::stdio;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("ax_browse=info".parse()?),
        )
        .init();

    let chromium_path = std::env::args()
        .skip_while(|a| a != "--chromium")
        .nth(1);

    let server = AxBrowseMcp::new(chromium_path).await?;
    let service = server.serve(stdio()).await?;
    service.waiting().await?;

    Ok(())
}
