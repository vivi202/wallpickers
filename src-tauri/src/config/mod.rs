use serde_derive::Deserialize;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize)]
pub struct Wallpickers {
    pub wallpapers_dir: String,
    pub theme_dir: Option<String>,
    pub thumbnails_dir: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WallpaperHooks {
    pub pre_hook: String,
    pub cmd: String,
    pub post_hook: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ThumbnailGeneration {
    pub max_width: u32,
    pub max_height: u32,
    pub preserve_aspect: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub wallpickers: Wallpickers,
    pub wallpaper_hooks: WallpaperHooks,
    pub thumbnail_generation: ThumbnailGeneration,
}

pub fn load_config(config_path: &PathBuf) -> Result<Config, Box<dyn Error>> {
    let config_str = fs::read_to_string(config_path)?;
    let config = toml::from_str::<Config>(&config_str)?;
    Ok(config)
}
