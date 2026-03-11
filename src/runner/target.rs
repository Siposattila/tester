use std::{error::Error, path::PathBuf};

use async_trait::async_trait;

use crate::runner::target::dotnet::Dotnet;

pub(crate) mod dotnet;

#[derive(Clone, Debug)]
pub(crate) enum Target {
    Dotnet,
}

impl Target {
    pub fn new(target: String) -> Target {
        target.into()
    }
}

impl From<String> for Target {
    fn from(value: String) -> Self {
        match value.as_str() {
            "dotnet" => Target::Dotnet,
            _ => Target::Dotnet,
        }
    }
}

impl From<Target> for String {
    fn from(value: Target) -> Self {
        match value {
            Target::Dotnet => "dotnet".into(),
        }
    }
}

#[derive(Debug)]
pub(crate) struct TargetBuilder {
    pub target: Target,
    pub args: Vec<String>,
}

impl TargetBuilder {
    pub fn new(target: Target) -> Self {
        Self {
            target: target.clone(),
            args: vec![target.into()],
        }
    }

    #[tracing::instrument]
    pub fn add_flag(mut self, flag: &str) -> Self {
        self.args.push(flag.into());
        self
    }

    #[tracing::instrument]
    pub fn add_flag_with_value(mut self, flag: &str, value: &str) -> Self {
        self.args.push(flag.into());
        self.args.push(value.into());
        self
    }

    fn build(self) -> impl RunnableTarget {
        match self.target {
            Target::Dotnet => Dotnet::new(self.args),
        }
    }
}

#[async_trait]
pub(crate) trait RunnableTarget {
    async fn run(self, working_dir: PathBuf) -> Result<String, Box<dyn Error + Send + Sync>>;
}
