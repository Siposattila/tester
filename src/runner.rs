use std::{error::Error, fs, path::PathBuf, sync::Arc};

use tokio::{spawn, sync::Semaphore};

use crate::{
    cli::Cli,
    runner::target::{RunnableTarget, Target, dotnet::build_dotnet_target},
};

mod target;

#[derive(Debug)]
pub(crate) struct Runner {
    cli_args: Cli,
    target: Target,
    jobs: Vec<PathBuf>,
}

impl Runner {
    pub fn new(cli_args: Cli) -> Result<Self, Box<dyn Error>> {
        let raw_target = cli_args.target.clone();

        if !cli_args.input_path.is_dir() || !cli_args.output_path.is_dir() {
            return Err("Argument error input or output path is not a directory!".into());
        }

        let mut jobs: Vec<PathBuf> = Vec::new();

        for entry in fs::read_dir(&cli_args.input_path)? {
            let entry = entry?;
            let entry_path = entry.path();

            if entry_path.is_dir() {
                jobs.push(entry_path);
            }
        }

        Ok(Self {
            cli_args,
            target: Target::new(raw_target),
            jobs,
        })
    }

    pub async fn execute(self) {
        let sem = Arc::new(Semaphore::new(3));

        for job in self.jobs {
            let permit = sem.clone().acquire_owned().await.unwrap();

            let target = self.target.clone();
            let output_path = self.cli_args.output_path.to_str().unwrap().to_string();

            spawn(async move {
                match target {
                    Target::Dotnet => {
                        let result = build_dotnet_target(output_path).run(job).await;

                        match result {
                            Ok(output) => tracing::info!("{}", output),
                            Err(err) => tracing::error!("process failed with: {}", err),
                        }
                    }
                }

                drop(permit);
            })
            .await
            .expect("process failed to run");
        }
    }
}
