use crate::theme;
use crate::thumbnail;
use crate::thumbnail::generation::GenerationConfig;
use crate::{
    cli,
    config::{load_config, Config},
};
use std::io;
use std::process::exit;
use std::process::ExitStatus;
use std::str::FromStr;
use std::{
    collections::HashMap,
    env, fs,
    path::PathBuf,
    sync::{Arc, Condvar, Mutex},
};

pub struct AppState {
    pub config: Config,
    pub theme_dir: PathBuf,
    pub wallpapers_map: Arc<Mutex<HashMap<String, String>>>,
    pub generation_done: Arc<(Mutex<bool>, Condvar)>,
}

fn run_pre_hook(state: &AppState) -> io::Result<ExitStatus> {
    let pre_hook = &state.config.wallpaper_hooks.pre_hook;
    lauch_command(pre_hook)
}

fn run_post_hook(state: &AppState) -> io::Result<ExitStatus> {
    let post_hook = &state.config.wallpaper_hooks.post_hook;
    lauch_command(post_hook)
}

fn lauch_command(cmd: &str) -> io::Result<ExitStatus> {
    println!("Launching command: {}", cmd);
    std::process::Command::new("sh").arg("-c").arg(cmd).status()
}

fn activate_wallpaper(state: &AppState, img: &str) -> io::Result<ExitStatus> {
    let command = &state.config.wallpaper_hooks.cmd;
    let processed_cmd = command.replace("$IMG", img);
    lauch_command(&processed_cmd)
}

pub fn select_wallpaper(state: &AppState, selected_wallpaper: &str) -> io::Result<()> {
    if !state.config.wallpaper_hooks.pre_hook.is_empty() {
        let status = run_pre_hook(state)?;
        if !status.success() {
            println!(
                "Failed to run pre_hook, exit code: {}",
                status.code().unwrap()
            );
        }
    }

    let wallpapers_map = state.wallpapers_map.lock().unwrap();
    let status = activate_wallpaper(state, wallpapers_map.get(selected_wallpaper).unwrap())?;
    if !status.success() {
        println!(
            "Failed to run command, exit code: {}",
            status.code().unwrap()
        );
    }

    if !state.config.wallpaper_hooks.post_hook.is_empty() {
        let status = run_post_hook(state)?;
        if !status.success() {
            println!(
                "Failed to run post_hook, exit code: {}",
                status.code().unwrap()
            );
        }
    }
    Ok(())
}

pub fn list_wallpapers(state: &AppState) -> Result<Vec<String>, ()> {
    let (done, cvar) = &*state.generation_done;

    let mut done = done.lock().unwrap();
    while !*done {
        done = cvar.wait(done).unwrap();
    }

    let map = state.wallpapers_map.lock().unwrap();

    let mut wallpapers: Vec<_> = map.keys().into_iter().cloned().collect();

    wallpapers.sort();
    Ok(wallpapers)
}

fn process_wallpapers(
    config: &Config,
    thumbnails_dir: &PathBuf,
    map: Arc<Mutex<HashMap<String, String>>>,
    generation_done: Arc<(Mutex<bool>, Condvar)>,
) {
    let generation_config = GenerationConfig {
        max_width: config.thumbnail_generation.max_width,
        max_height: config.thumbnail_generation.max_height,
        preserve_aspect: config.thumbnail_generation.preserve_aspect,
    };

    let res = thumbnail::process_wallpapers(
        thumbnails_dir.join("state.json"),
        (&config.wallpickers.wallpapers_dir).into(),
        thumbnails_dir.clone(),
        generation_config,
    )
    .unwrap();

    let mut map = map.lock().unwrap();
    for t in res {
        map.insert(
            t.thumbnail_path.display().to_string(),
            t.wallpaper_path.display().to_string(),
        );
    }
    // Signal that generation is done
    let (lock, cvar) = &*generation_done;
    let mut done = lock.lock().unwrap();
    *done = true;
    cvar.notify_all(); // wake up any waiting commands
}

pub fn copy_dir_all(src: &PathBuf, dst: &PathBuf) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

pub fn init(app_dir: PathBuf, app: tauri::AppHandle) -> AppState {
    let cli = cli::load();

    let config_path = PathBuf::from(env::var("HOME").unwrap()).join(cli.config_path);

    let config_dir = match config_path.parent() {
        Some(dir) => dir.to_owned(),
        None => {
            println!("Failed to get config directory");
            exit(1);
        }
    };

    if !config_dir.exists() {
        let template_dir = match PathBuf::from_str("/usr/share/wallpickers/config") {
            Ok(dir) => dir,
            Err(_) => {
                println!("Failed to get template config directory");
                exit(1);
            }
        };

        if copy_dir_all(&template_dir, &template_dir).is_err() {
            println!("Failed to create config directory");
            exit(1);
        }
    }

    println!("Using config: {}", &config_path.display());

    if !app_dir.exists() {
        if let Err(e) = fs::create_dir_all(&app_dir) {
            println!("Failed to create app directory: {}", e);
        }
        println!("Created app directory: {}", &app_dir.display());
    }

    //Parse the wallpickers configuration file
    let config = match load_config(&config_path) {
        Ok(config) => config,
        Err(e) => {
            println!("Failed to load config {}", e);
            exit(1);
        }
    };

    let thumbnails_dir = match &config.wallpickers.thumbnails_dir {
        Some(dir) => PathBuf::from_str(&dir).unwrap(),
        None => app_dir.join("thumbnails"),
    };

    if !thumbnails_dir.exists() {
        if let Err(e) = fs::create_dir_all(&thumbnails_dir) {
            println!("Failed to create thumbnails directory: {}", e);
            exit(1);
        }
        println!(
            "Created thumbnails directory: {}",
            &thumbnails_dir.display()
        );
    }

    let wallpapers_map = Arc::new(Mutex::new(HashMap::new()));
    let generation_done = Arc::new((Mutex::new(false), Condvar::new()));

    let config_dir = match config_path.parent() {
        Some(dir) => dir,
        None => {
            println!("Failed to get config directory");
            exit(1);
        }
    };

    let css_path = match &config.wallpickers.theme_dir {
        Some(dir) => PathBuf::from_str(&dir).unwrap(),
        None => config_dir.join("theme"),
    };

    theme::hotreload::watch_css(app, css_path.clone());

    let thumbnails_dir_clone = thumbnails_dir.clone();
    let generation_done_clone = generation_done.clone();
    let wallpapers_map_clone = wallpapers_map.clone();
    let config_clone = config.clone();

    std::thread::spawn(move || {
        process_wallpapers(
            &config_clone,
            &thumbnails_dir_clone,
            wallpapers_map_clone,
            generation_done_clone,
        );
    });

    let app_state = AppState {
        config,
        theme_dir: css_path.into(),
        wallpapers_map,
        generation_done,
    };

    app_state
}
