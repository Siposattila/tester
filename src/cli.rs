use std::path::PathBuf;

use clap::Parser;

/// The cli interface flags that are needed for the tester to run.
#[derive(Parser, Debug)]
pub(crate) struct Cli {
    /// The target the tester will try to run the tests with.
    pub target: String,
    /// The input path of the of the projects that are needed to be tested.
    pub input_path: PathBuf,
    /// The output path where the results should be produced.
    pub output_path: PathBuf,
}
