use std::path::PathBuf;
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct CliArgs {
    /// Sets a custom config file
    #[arg(
        short,
        long,
        value_name = "FILE",
        default_value = ".config/wallpickers/config.toml"
    )]
    pub config_path: PathBuf,
}
pub fn load() -> CliArgs {
    CliArgs::parse()
}