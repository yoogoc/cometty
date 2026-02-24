use clap::Parser;
use cometty::error::AppResult;
use cometty::utils::init_logging;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "Cometty")]
#[command(about = "GPU-accelerated terminal emulator with AI integration", long_about = None)]
#[command(version)]
struct Args {
    /// Path to config file
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
}

#[tokio::main]
async fn main() -> AppResult<()> {
    let args = Args::parse();

    // Initialize logging
    init_logging(args.debug)?;

    tracing::info!("Starting Cometty v{}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config = cometty::config::loader::ConfigLoader::load(args.config)?;
    tracing::debug!("Config loaded: theme={}", config.theme.name);

    // Create app model
    let _app_model = cometty::app::AppModel::new(config);
    tracing::info!("App model created");

    // TODO: Initialize GPUI application (阶段2)
    tracing::info!("Ready for GPUI initialization in next stage");

    Ok(())
}
