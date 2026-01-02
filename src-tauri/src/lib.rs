mod app;
mod cli;
mod config;
mod theme;
mod thumbnail;
use app::{init, AppState};

use std::{env, process::exit};
use tauri::{Manager, State};

#[tauri::command]
fn load_user_css(state: State<'_, AppState>) -> Result<String, String> {
    println!("Loading user css");
    theme::generate_css(&state)
}

//Returns the wallpapers that are available in wallpapers_dir
#[tauri::command]
async fn list_wallpapers(state: State<'_, AppState>) -> Result<Vec<String>, ()> {
    app::list_wallpapers(&state)
}

#[tauri::command]
async fn select_wallpaper(state: State<'_, AppState>, path: &str) -> Result<(), String> {
    app::select_wallpaper(&state, path).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    //Generate thumbnails if needed

    tauri::Builder::default()
        .setup(move |app| {
            let data_dir = app.path().app_data_dir().expect("Failed to get app dir");
            println!("app_dir: {}", &data_dir.display());

            let app_state = init(data_dir, app.handle().clone());

            //Inject css
            match app.get_webview_window("main") {
                Some(window) => {
                    let css = theme::generate_css(&app_state).unwrap();
                    let js = format!(
                        r#"
                let style = document.createElement('style');
                style.id = 'dynamic-config-css';
                style.innerHTML = `{}`;
                document.head.appendChild(style);
                "#,
                        css.replace('`', "\\`") // escape backticks
                    );

                    window.eval(&js).unwrap();
                }
                None => {
                    println!("No webview window found");
                    exit(1);
                }
            }

            app.manage(app_state);

            println!("Setup done");
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_wallpapers,
            select_wallpaper,
            load_user_css
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
