use std::{error::Error, path::PathBuf};

use async_trait::async_trait;
use tokio::process::Command;

use crate::runner::target::{RunnableTarget, Target, TargetBuilder};

#[derive(Debug)]
pub(super) struct Dotnet {
    args: Vec<String>,
}

impl Dotnet {
    pub fn new(args: Vec<String>) -> Self {
        Self { args }
    }
}

#[async_trait]
impl RunnableTarget for Dotnet {
    #[tracing::instrument]
    async fn run(self, working_dir: PathBuf) -> Result<String, Box<dyn Error + Send + Sync>> {
        tracing::info!("running dotnet target");

        Ok(String::from_utf8_lossy(
            &Command::new("dotnet")
                .current_dir(working_dir)
                .args(self.args)
                .output()
                .await?
                .stdout,
        )
        .to_string())
    }
}

#[tracing::instrument]
pub(crate) fn build_dotnet_target(output_path: String) -> impl RunnableTarget {
    TargetBuilder::new(Target::Dotnet)
        .add_flag("test")
        .add_flag_with_value("--logger", "html")
        .add_flag_with_value("--results-directory", output_path.as_str())
        .add_flag("--nologo")
        .add_flag_with_value("--verbosity", "quiet")
        .build()
}
