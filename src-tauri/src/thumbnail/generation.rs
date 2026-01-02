//Takes a list of wallpapers and generate thumbnails
use image::imageops::{resize, FilterType};
use image::{GenericImageView, ImageError};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug)]
pub struct GeneratedThumbnail {
    pub wallpaper: PathBuf,
    pub thumbnail: PathBuf,
}

#[derive(Eq, PartialEq, Debug, Clone, Serialize, Deserialize)]
pub struct GenerationConfig {
    pub max_width: u32,
    pub max_height: u32,
    pub preserve_aspect: bool,
}

//takes a list of wallpapers and generate thumbnails
pub fn generate_thumbnails(
    wallpapers: Vec<PathBuf>,
    dst_folder: &PathBuf,
    generation_config: GenerationConfig,
) -> Vec<Result<GeneratedThumbnail, ImageError>> {

    wallpapers
        .into_par_iter()
        .map(|wallpaper| {
            let wallpaper_file = wallpaper.file_name().unwrap();
            let thumbnail_path = dst_folder.join(wallpaper_file);
            generate_thumbnail(&wallpaper, &thumbnail_path, generation_config.clone()).map(
                |thumbnail_path| GeneratedThumbnail {
                    thumbnail: thumbnail_path,
                    wallpaper,
                },
            )
        })
        .collect()
}

//Generate a single thumbnail from a wallpaper
fn generate_thumbnail(
    src: &PathBuf,
    dst: &PathBuf,
    generation_config: GenerationConfig,
) -> Result<PathBuf, ImageError> {
    let img = image::open(src)?;

    let (width, height) = img.dimensions();
    let width_ratio = generation_config.max_width as f32 / width as f32;
    let height_ratio = generation_config.max_height as f32 / height as f32;

    let (new_width, new_height) = if generation_config.preserve_aspect {
        let ratio = width_ratio.min(height_ratio);
        let new_width = (width as f32 * ratio).round() as u32;
        let new_height = (height as f32 * ratio).round() as u32;
        (new_width, new_height)
    } else {
        let new_width = (width as f32 * width_ratio).round() as u32;
        let new_height = (height as f32 * height_ratio).round() as u32;
        (new_width, new_height)
    };

    let resized = resize(&img, new_width, new_height, FilterType::Lanczos3);
    resized.save(dst)?;

    Ok(dst.clone())
}
