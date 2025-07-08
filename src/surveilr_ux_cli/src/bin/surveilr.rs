use clap::Parser;
use surveilr::{service_management, Cli};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Install default crypto provider for rustls
    rustls::crypto::aws_lc_rs::default_provider().install_default()
        .map_err(|_| anyhow::anyhow!("Failed to install default crypto provider"))?;
    let cli = Cli::parse();

    if (service_management::start(&cli)?).is_some() {
        surveilr::execute(&cli).await?;
        // let tracer = global::tracer("surveilr");
        // tracer.build(builder)
        // tracer.in_span("main", |cx| {
        // });
        // drop(span);
    } else {
        surveilr::execute(&cli).await?;
    }

    Ok(())
}
