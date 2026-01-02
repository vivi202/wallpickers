pub mod generation;
mod state;

use crate::thumbnail::{
    generation::{generate_thumbnails, GenerationConfig},
    state::WallpaperHash,
};
use state::State;
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::PathBuf,
};

pub fn list_wallpapers(wallpapers_dir: PathBuf) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(wallpapers_dir)? {
        let entry = entry?;
        files.push(entry.path());
    }

    Ok(files)
}

fn clear_dir(path: &PathBuf) -> io::Result<()> {
    if !path.exists() {
        return Ok(());
    }

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            fs::remove_dir_all(path)?
        } else {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

pub fn process_wallpapers(
    state_path: PathBuf,
    wallpapers_dir: PathBuf,
    thumbnails_dir: PathBuf,
    generation_config: GenerationConfig,
) -> Result<Vec<State>, String> {
    let wallpapers = list_wallpapers(wallpapers_dir).map_err(|_| "Failed to list wallpapers")?;

    match State::load(&state_path) {
        Ok(states) => sync_wallpapers_thumbnails(
            &state_path,
            &thumbnails_dir,
            &generation_config,
            &wallpapers,
            states,
        ),
        Err(_) => {
            regenerate_all_thumbnails(state_path, thumbnails_dir, generation_config, wallpapers)
        }
    }
}

fn sync_wallpapers_thumbnails(
    state_path: &PathBuf,
    thumbnails_dir: &PathBuf,
    generation_config: &GenerationConfig,
    wallpapers: &Vec<PathBuf>,
    states: Vec<State>,
) -> Result<Vec<State>, String> {
    println!("Loaded state");
    let mut state_map: HashMap<PathBuf, State> = HashMap::new();
    let wallpaper_set: HashSet<PathBuf> = wallpapers.iter().cloned().collect();

    for state in &states {
        //Check if wallpaper exist
        //If it doesn't delete the corrisponding thumbnail
        match wallpaper_set.get(&state.wallpaper_path) {
            Some(_) => {
                //Check if thumbnail exists in fs
                if fs::metadata(&state.thumbnail_path).is_ok() {
                    state_map.insert(state.wallpaper_path.clone(), state.clone());
                }
            }
            None => {
                //delete thumbnail
                let _ = std::fs::remove_file(&state.thumbnail_path);
                println!("Removed {}", &state.thumbnail_path.display());
            }
        }
    }

    let mut to_be_generated: Vec<PathBuf> = Vec::new();

    let mut wallpaper_hash: HashMap<PathBuf, WallpaperHash> = HashMap::new();

    for wallpaper in wallpapers {
        //get wallpapers metadata
        let hash = WallpaperHash::from_file(&wallpaper, 256).unwrap();
        match state_map.get(wallpaper) {
            Some(state) => {
                //Check metadata
                if state.hash != hash {
                    println!("Hash is different, generating:{}", &wallpaper.display());
                    to_be_generated.push(wallpaper.clone());
                    wallpaper_hash.insert(wallpaper.clone(), hash);
                } else if state.generation_config != *generation_config {
                    to_be_generated.push(wallpaper.clone());
                }
            }
            None => {
                to_be_generated.push(wallpaper.clone());
                wallpaper_hash.insert(wallpaper.clone(), hash);
            }
        }
    }

    let generated_thumnails =
        generate_thumbnails(to_be_generated, thumbnails_dir, generation_config.clone());

    //add generated thumbnails to state
    for thumbnail in generated_thumnails {
        println!("{:#?}", &thumbnail);
        match thumbnail {
            Ok(thumbnail) => match state_map.get_mut(&thumbnail.wallpaper) {
                Some(state) => {
                    //Update hash
                    if let Some(hash) = wallpaper_hash.get(&state.wallpaper_path) {
                        state.hash = hash.clone();
                    }

                    state.generation_config = generation_config.clone();
                }
                None => {
                    let state = State {
                        wallpaper_path: thumbnail.wallpaper.clone(),
                        thumbnail_path: thumbnail.thumbnail.clone(),
                        hash: wallpaper_hash.get(&thumbnail.wallpaper).unwrap().clone(),
                        generation_config: generation_config.clone(),
                    };
                    state_map.insert(thumbnail.wallpaper, state);
                }
            },
            Err(_) => {}
        }
    }

    let new_states = state_map.values().cloned().collect();

    if State::store(&new_states, state_path.clone()).is_err() {
        return Err("Failed to store state".into());
    }

    Ok(new_states)
}

fn regenerate_all_thumbnails(
    state_path: PathBuf,
    thumbnails_dir: PathBuf,
    generation_config: GenerationConfig,
    wallpapers: Vec<PathBuf>,
) -> Result<Vec<State>, String> {
    let mut state = Vec::new();
    //delete all thumbnails and generate new ones
    let _ = clear_dir(&thumbnails_dir);

    let generated_thumbnails =
        generation::generate_thumbnails(wallpapers, &thumbnails_dir, generation_config.clone());

    for thumb in generated_thumbnails {
        println!("{:#?}", &thumb);
        if let Ok(thumb) = thumb {
            let hash = WallpaperHash::from_file(&thumb.wallpaper, 256).unwrap();
            state.push(State {
                wallpaper_path: thumb.wallpaper.clone(),
                thumbnail_path: thumb.thumbnail.clone(),
                hash,
                generation_config: generation_config.clone(),
            });
        }
    }

    //update state
    if State::store(&state, state_path).is_err() {
        return Err("Failed to store state".into());
    }

    Ok(state)
}
