use clap::Parser;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

use crate::{cli::Cli, runner::Runner};

mod cli;
mod runner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .finish();

    tracing::subscriber::set_global_default(subscriber)
        .expect("setting global default tracing subscriber failed");

    let runner = Runner::new(args)?;

    runner.execute().await;

    Ok(())
}
