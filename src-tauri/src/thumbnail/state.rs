use serde_derive::{Deserialize, Serialize};
use xxhash_rust::xxh3::xxh3_64;

use std::{
    fs::File,
    io::{self, Read, Seek},
    path::PathBuf,
};

use crate::thumbnail::generation::GenerationConfig;

pub enum StateError {
    FailedOpen,
    FailedParse,
    FailedStore,
    FailedWrite,
}

#[derive(Eq, PartialEq, Clone, Serialize, Deserialize)]
pub struct WallpaperHash {
    top: String,
    bottom: String,
}

impl WallpaperHash {
    pub fn from_file(path: &PathBuf, bytes: usize) -> Result<Self, io::Error> {
        let mut file = File::open(path)?;
        let mut head_bytes = vec![0u8; bytes];
        let head_size = file.read(&mut head_bytes)?;
        head_bytes.truncate(head_size);

        let mut tail_bytes = vec![0u8; bytes];
        let size = file.metadata()?.len();
        let tail_size = bytes.min(size as usize);
        file.seek(io::SeekFrom::End(-(tail_size as i64)))?;
        file.read_exact(&mut tail_bytes)?;

        let top_hash = xxh3_64(&head_bytes);
        let bottom_hash = xxh3_64(&tail_bytes);

        Ok(Self {
            top: format!("{}", top_hash),
            bottom: format!("{}", bottom_hash),
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct State {
    pub wallpaper_path: PathBuf,
    pub thumbnail_path: PathBuf,
    pub hash: WallpaperHash,
    pub generation_config: GenerationConfig,
}

impl State {
    pub fn load(path: &PathBuf) -> Result<Vec<State>, StateError> {
        match std::fs::read_to_string(path) {
            Ok(json_string) => match serde_json::from_str(&json_string) {
                Ok(state) => Ok(state),
                Err(_) => Err(StateError::FailedParse),
            },
            Err(_) => Err(StateError::FailedOpen),
        }
    }

    pub fn store(states: &Vec<State>, path: PathBuf) -> Result<(), StateError> {
        let json_string = serde_json::to_string(&states).map_err(|_| StateError::FailedStore)?;
        std::fs::write(path, json_string).map_err(|_| StateError::FailedWrite)
    }
}
